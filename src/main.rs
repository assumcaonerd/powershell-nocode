use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

#[derive(Serialize)]
struct GeminiRequest {
    contents: Vec<Content>,
}

#[derive(Serialize)]
struct Content {
    parts: Vec<Part>,
}

#[derive(Serialize, Deserialize)]
struct Part {
    text: String,
}

#[derive(Deserialize)]
struct GeminiResponse {
    candidates: Option<Vec<Candidate>>,
}

#[derive(Deserialize)]
struct Candidate {
    content: Option<CandidateContent>,
}

#[derive(Deserialize)]
struct CandidateContent {
    parts: Option<Vec<Part>>,
}

const MODELO: &str = "gemini-3.5-flash-lite";

fn caminho_chave() -> PathBuf {
    let mut path = PathBuf::from(env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string()));
    path.push(".psai_key");
    path
}

fn obter_api_key() -> Option<String> {
    if let Ok(key) = env::var("GEMINI_API_KEY") {
        if !key.trim().is_empty() {
            return Some(key.trim().to_string());
        }
    }

    let arquivo = caminho_chave();
    if let Ok(key) = fs::read_to_string(&arquivo) {
        if !key.trim().is_empty() {
            return Some(key.trim().to_string());
        }
    }

    println!("=== Configuracao Inicial do PSAI ===");
    println!("Pegue sua chave gratuita em: https://google.com");
    print!("Cole sua chave Gemini API aqui (AIza...): ");
    io::stdout().flush().unwrap();

    let mut entrada = String::new();
    io::stdin().read_line(&mut entrada).ok()?;
    let chave = entrada.trim().to_string();

    if chave.is_empty() {
        return None;
    }

    let _ = fs::write(&arquivo, &chave);
    println!("Chave salva com sucesso!\n");
    Some(chave)
}

fn comando_perigoso(cmd: &str) -> bool {
    let c = cmd.to_lowercase();
    let palavras_risco = ["remove-item", "del ", "erase ", "rmdir", "stop-process", "taskkill", "restart-computer", "shutdown", "format-volume", "clear-content", "disable-", "uninstall-", "out-file", "export-csv"];
    palavras_risco.iter().any(|p| c.contains(p))
}

fn pedir_comando_gemini(api_key: &str, prompt: &str) -> Option<String> {
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
        MODELO, api_key
    );

    let req_body = GeminiRequest {
        contents: vec![Content {
            parts: vec![Part {
                text: prompt.to_string(),
            }],
        }],
    };

    let client = reqwest::blocking::Client::new();
    let res = match client.post(&url).json(&req_body).send() { Ok(r) => r, Err(e) => { eprintln!("Erro Rede: {}", e); return None; } };

    if !res.status().is_success() { eprintln!("Erro Google ({}): {}", res.status(), res.text().unwrap_or_default()); return None; }

    let data: GeminiResponse = res.json().ok()?;
    let texto = data
        .candidates?
        .into_iter()
        .next()?
        .content?
        .parts?
        .into_iter()
        .next()?
        .text;

    let texto_limpo = texto.replace("```powershell", "").replace("```", "");
    let comando = texto_limpo.trim().trim_start_matches("powershell").trim();

    if comando.is_empty() {
        None
    } else {
        Some(comando.to_string())
    }
}

fn executar_powershell(cmd: &str) -> (bool, String, String) {
    let cmd_utf8 = format!(
        "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; {}",
        cmd
    );

    let output = Command::new("powershell")
        .args(["-NoProfile", "-Command", &cmd_utf8])
        .output()
        .expect("Falha ao executar");

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    (output.status.success(), stdout, stderr)
}

fn processar_pedido(api_key: &str, pedido_usuario: &str, historico: &mut Vec<String>) {
    let contexto = if historico.is_empty() {
        String::new()
    } else {
        format!("Historico recente da conversa:\n{}\n\n", historico.join("\n"))
    };

    let mut prompt_atual = format!("Voce e um engenheiro especialista em diagnostico de hardware e Windows PowerShell 5.1. Responda APENAS com um unico comando PowerShell valido em uma linha, sem crases ou texto extra. REGRAS: 1. DETALHAMENTO MAXIMO: Para qualquer hardware ou sistema (RAM, CPU, GPU, disco, placa-mae, rede, bateria, SO), extraia TODOS os detalhes tecnicos disponiveis (fabricante, modelo, capacidade, velocidade, arquitetura, status, slots, interfaces) usando Format-List ou Format-Table. 2. TRADUCAO HUMANA: NUNCA exiba bytes crus (converta para GB ou MB) e NUNCA exiba codigos numericos brutos do WMI/CIM (traduza SMBIOSMemoryType 20=DDR 21=DDR2 24=DDR3 26=DDR4 34=DDR5, MediaType, Architecture, NetConnectionStatus para nomes reais em portugues). 3. NUNCA salve em arquivos sem pedido explicito. 4. Para saudacoes, duvidas ou explicacoes sobre o historico, responda de forma didatica em portugues usando Write-Host \"sua resposta\". {}Pedido atual: {}", contexto, pedido_usuario
    );

    let mut comando = match pedir_comando_gemini(api_key, &prompt_atual) {
        Some(c) => c,
        None => {
            eprintln!("Erro ao conectar com o Gemini. Verifique sua internet ou chave API.");
            return;
        }
    };

    for tentativa in 1..=2 {
        if comando_perigoso(&comando) {
            println!("[Comando]: {}", comando);
            print!("Confirmar execucao? [s/N]: ");
            io::stdout().flush().unwrap();

            let mut confirmacao = String::new();
            io::stdin().read_line(&mut confirmacao).unwrap();
            let resp = confirmacao.trim().to_lowercase();

            if resp != "s" && resp != "sim" {
                println!("Cancelado.");
                return;
            }
        }

        let (sucesso, saida, erro) = executar_powershell(&comando);
        let saida_limpa = saida.trim();

        if sucesso && !saida_limpa.is_empty() {
            println!("{}", saida_limpa);
            historico.push(format!(
                "Usuario: '{}' -> Saida: '{}'",
                pedido_usuario,
                saida_limpa.lines().take(6).collect::<Vec<_>>().join(" | ")
            ));
            if historico.len() > 4 {
                historico.remove(0);
            }
            return;
        } else if tentativa == 1 {
            let motivo = if !sucesso {
                format!("deu erro: {}", erro.lines().next().unwrap_or("erro"))
            } else {
                "nao retornou dados na tela".to_string()
            };
            prompt_atual = format!(
                "O comando '{}' {}. Gere um comando PowerShell 5.1 valido ou responda em portugues via Write-Host \"...\" para: {}",
                comando, motivo, pedido_usuario
            );
            if let Some(cmd_corrigido) = pedir_comando_gemini(api_key, &prompt_atual) {
                comando = cmd_corrigido;
                continue;
            }
        }

        if !sucesso {
            eprintln!("Erro: {}", erro.lines().next().unwrap_or("Falha ao executar"));
        }
        return;
    }
}

fn main() {
    let api_key = match obter_api_key() {
        Some(k) => k,
        None => {
            println!("Chave API invalida. Encerrando.");
            return;
        }
    };

    let args: Vec<String> = env::args().skip(1).collect();
    let mut historico: Vec<String> = Vec::new();

    if !args.is_empty() {
        if args.len() == 1 && args[0].eq_ignore_ascii_case("chave") {
            let _ = fs::remove_file(caminho_chave());
            println!("Chave removida. Abra o psai novamente para inserir uma nova.");
            return;
        }
        processar_pedido(&api_key, &args.join(" "), &mut historico);
        return;
    }

    let _ = Command::new("powershell").args(["-NoProfile", "-Command", "Clear-Host"]).status();

    loop {
        print!("\n> ");
        io::stdout().flush().unwrap();

        let mut entrada = String::new();
        if io::stdin().read_line(&mut entrada).is_err() {
            break;
        }

        let pedido = entrada.trim();
        if pedido.is_empty() {
            continue;
        }
        if pedido.eq_ignore_ascii_case("sair") || pedido.eq_ignore_ascii_case("exit") {
            break;
        }

        processar_pedido(&api_key, pedido, &mut historico);
    }
}













