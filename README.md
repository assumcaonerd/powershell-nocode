![PSAI — PowerShell No-Code](banner.jpeg)

# PSAI — PowerShell No-Code

Control Windows PowerShell using natural language (plain English or Portuguese) instead of memorizing technical syntax. Built in **Rust** and powered by the free **Google Gemini API**.

---

## One-Line Installation (Windows PowerShell)

Open PowerShell and run:

```powershell
irm https://raw.githubusercontent.com/assumcaonerd/powershell-nocode/main/install.ps1 | iex
```

Then close and reopen Windows PowerShell. On the first launch, paste your free API key from [Google AI Studio](https://aistudio.google.com/app/apikey).

## Features
- **Zero-Syntax Interface:** Opens directly into a clean natural-language prompt (`> `).
- **Deep Hardware & System Diagnostics:** Translates raw Windows WMI/CIM codes (DDR4, VRAM, slots, disks, network) into human-readable tables.
- **Built-in Safety Lock:** Read-only queries run immediately; destructive commands (delete, stop process, shutdown, overwrite) require explicit confirmation (`[s/N]`).
- **Context Memory:** Remembers recent interactions for follow-up questions.

## Usage
- Type any request naturally and press `Enter`.
- Type `sair` (or `exit`) to return to the standard PowerShell prompt.
- Run `psai chave` in standard PowerShell to replace your saved API key.

## Build from Source
```powershell
git clone https://github.com/assumcaonerd/powershell-nocode.git
cd powershell-nocode
cargo build --release
```


## Uninstall (One-Line)
```powershell
irm https://raw.githubusercontent.com/assumcaonerd/powershell-nocode/main/uninstall.ps1 | iex
```

## License
Distributed under the MIT License. See `LICENSE` for more information.

