<img src="docs/img/logo.svg" width="96" alt="turkcelint logo">

# turkcelint

**An agent skill with a std-only Rust binary & zero-dependency Python CLI that checks whether an AI rewrite of Turkish text changed its meaning.**
*Türkçe metni yeniden yazan yapay zekânın anlamı bozup bozmadığını denetler.*

[![Release](https://img.shields.io/github/v/release/vandrak/turkcelint)](https://github.com/vandrak/turkcelint/releases) [![Rust CI](https://github.com/vandrak/turkcelint/actions/workflows/rust.yml/badge.svg)](https://github.com/vandrak/turkcelint/actions/workflows/rust.yml) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE) ![Rust std-only](https://img.shields.io/badge/rust-std--only-DEA584) ![Python 3.8+](https://img.shields.io/badge/python-3.8%2B-3776AB) ![Zero dependencies](https://img.shields.io/badge/dependencies-0-brightgreen) [![Agent Skill](https://img.shields.io/badge/Agent%20Skill-SKILL.md-8A2BE2)](https://agentskills.io/specification)

[Türkçe](README.md)

An AI "fixing" a text can turn "may" into "will", drop a negation or change a number. `turkcelint` compares the source with the rewrite and lists those differences. It makes no model or network calls and never saves your text.

**Rust-first:** `turkcelint-rs` (`v0.5.0`) is std-only, 0 dependencies, `135/135` Python parity; cold start `87.6 -> 8.2 ms` (10.7x). The Python CLI remains as an equivalent alternative. It is not an AI-detector bypass tool.

![Example: 5 meaning changes found in a rewrite](docs/img/overview.en.svg)

## Try it in 10 seconds

```bash
git clone https://github.com/vandrak/turkcelint && cd turkcelint
cargo run --quiet --manifest-path rust/Cargo.toml -- examples/kaynak.txt examples/cikti.txt
```

```text
Anlam kilidi: 3 fark
- olumsuzluk: kaynakta ['alınmaz', 'alınmaz'] | çıktıda ['ücretsizdir']
- zorunluluk: kaynakta [] | çıktıda ['yapmalısınız']
- olasılık: kaynakta ['yapılabilir'] | çıktıda []
```

The source said applications "may be made"; the rewrite says they "must be made". "Will not be considered" became "will be reviewed". The output reads fluently and reverses two rules. A correct rewrite is in `examples/cikti-dogru.txt`; the same command reports no difference for it.

<details>
<summary>Python alternative</summary>

```bash
python skills/turkcelint/scripts/turkcelint.py examples/kaynak.txt examples/cikti.txt
```
</details>

## What it checks

| Check | Example |
|---|---|
| Numbers and units | `3 gün` → `3 hafta`; `%5` equals `yüzde 5` |
| Currency | `₺500`, `500 TL` and `500 lira` are equal; `$500` is not. `5 bin` equals `5.000` |
| Dates, links, code | `15 Ocak`, URLs and `` `code` `` must stay as they are |
| Quotations | Text inside quotation marks is reported if it changes |
| Proper nouns and acronyms | Capitalised words outside sentence starts |
| Negation | `-ma/-me`, `-sız`, `-madan/-meden`, `değil`, `yok`, `hiç`, `asla` |
| Condition, obligation, possibility | `eğer`, `-malı`, `-ebilir` and similar |
| Partiality, generalisation, limits | `bazı`/`tüm`, `yaklaşık`, `yalnızca`, `en az`/`en çok`, `önce`/`sonra`, `brüt`/`net`, `hariç` |

Length ratio and sentence count are warnings only and do not affect the exit code.

## Usage

```bash
turkcelint source.txt output.txt             # two files
turkcelint source_dir output_dir             # same-named .txt and .md files, pair by pair
turkcelint --git notes.md                    # compare a file with its last committed (HEAD) version
turkcelint source.txt output.txt --json      # machine-readable output
turkcelint source.txt output.txt --renk      # coloured terminal output
```

Exit code: `0` no difference, `1` differences found, `2` usage or read error. In directory mode a file with no counterpart in the output directory counts as a difference.

### pre-commit hook

The hook compares changed Markdown and text files with their HEAD version before you commit and stops the commit if a number, negation or condition changed.

```yaml
# .pre-commit-config.yaml
repos:
  - repo: https://github.com/vandrak/turkcelint
    rev: v0.4.0
    hooks:
      - id: turkcelint
```

When the content was changed on purpose the hook still reports the difference. Review it, then commit with `SKIP=turkcelint git commit`.

## Install (Rust-first)

### Rust binary (primary, `turkcelint-rs` v0.5.0)

No external crates, no network/model calls; `135/135` parity with the Python script (`0/1/2` exit codes).

```bash
cd rust
cargo build --release --locked
# Windows: target\release\turkcelint-rs.exe
# Linux:   target/release/turkcelint-rs
./target/release/turkcelint-rs examples/kaynak.txt examples/cikti.txt --json
```

Static binaries are on the `v0.5.0` [Releases](https://github.com/vandrak/turkcelint/releases) page (Windows `x86_64-pc-windows-msvc`, Linux `x86_64-unknown-linux-musl`, with `SHA256SUMS.txt`).

### Python CLI / skill (alternative)

```bash
pipx install git+https://github.com/vandrak/turkcelint
# or
python skills/turkcelint/scripts/turkcelint.py source.txt output.txt
```

Skill install (Claude Code):

```text
/plugin marketplace add vandrak/turkcelint
/plugin install turkcelint@turkcelint
```

Other agents:

```bash
git clone https://github.com/vandrak/turkcelint && cd turkcelint
python kur.py                          # dry run: shows what it would do
python kur.py --hedef codex --yaz      # copies to ~/.agents/skills
python kur.py --hepsi --yaz            # every agent folder found on this machine
```

`~/.agents/skills` is the shared path. An older copy is moved to `~/.turkcelint-yedek/` first.

| Agent | Install | Status |
|---|---|---|
| Claude Code | `/plugin marketplace add vandrak/turkcelint`, then `/plugin install turkcelint@turkcelint` | tested |
| Codex CLI | `python kur.py --hedef codex --yaz` (`~/.agents/skills`) | per docs, untested |
| Gemini CLI | `gemini extensions install https://github.com/vandrak/turkcelint` or `python kur.py --yaz` | per docs, untested |
| Antigravity (agy) | `python kur.py --hedef antigravity --yaz` | per docs, untested |
| OpenCode | `python kur.py --hedef opencode --yaz` | per docs, untested |
| Hermes Agent | `python kur.py --hedef hermes --yaz` | per docs, untested |
| Cursor | `python kur.py --hedef cursor --yaz` | per docs, untested |
| Amp, Goose, Qwen Code, Factory Droid, Windsurf/Devin, Roo, Kilo | `python kur.py --yaz` | per docs, untested |
| GitHub Copilot | `python kur.py --hedef copilot --yaz` | per docs, untested |
| Cline | `python kur.py --hedef cline --yaz` | per docs, untested |
| Kiro | `python kur.py --hedef kiro --yaz` (Kiro CLI 3.7.1+ also reads `~/.agents/skills`) | per docs, untested |
| Aider and agents without skills | CLI + one line in your instructions file | manual |

"Per docs" rows are based on each agent's December 2026 documentation and were not run in those agents for this release. Please open an issue if something breaks.

### Install with your AI agent

Paste this into your agent (Claude Code, Codex, Gemini CLI, Cursor…) as is:

```text
Install the turkcelint tool from https://github.com/vandrak/turkcelint on this machine (Rust-first).
1. Rust binary (primary): clone the repo, run `cd rust && cargo build --release --locked`.
   Binary: ./target/release/turkcelint-rs (Windows: .exe). Requires Rust ≥ 1.85.
2. Python alternative: if Claude Code, run `claude plugin marketplace add vandrak/turkcelint` and
   `claude plugin install turkcelint@turkcelint`; otherwise run `python kur.py`, show me what it will do,
   and after I approve install with `python kur.py --hedef <name> --yaz` (claude,codex,gemini,opencode,cursor,agents,hermes,copilot,cline,antigravity,kiro).
3. Verify: run `turkcelint-rs examples/kaynak.txt examples/cikti.txt` (or the python version); it should report 3 differences.
4. Tell me what you wrote where and the paths of the backup files.
```

Summary for agents: [llms.txt](llms.txt).

## Rust port (`turkcelint-rs`) — details

`turkcelint-rs` (v0.5.0) is the primary runtime: std-only under `rust/`, no external crates, no network or model calls. JSON, CLI text output and exit-code (`0/1/2`) parity with the Python script is verified by `rust/tests/parite.py` (135/135 cases, 100%); lock tests run with `cargo test`.

```bash
cd rust
cargo build --release --locked
# Windows: target\release\turkcelint-rs.exe
# Linux:   target/release/turkcelint-rs
./target/release/turkcelint-rs examples/kaynak.txt examples/cikti.txt --json
```

Static binaries are downloadable from the `v0.5.0` Releases page: Windows (`+crt-static`, `x86_64-pc-windows-msvc`) and Linux (`x86_64-unknown-linux-musl`), with `SHA256SUMS.txt`.

![Python vs Rust cold start](docs/img/benchmark-rust.svg)

Over 30 cold runs, Python 3.14 → Rust median time was **87.6 → 8.2 ms (10.7x)**.

## Measurement

120 hand-written sentence pairs, 31 of them correct rewrites with suffix or sound changes.

| Set | False alarms | Missed meaning changes |
|---|---|---|
| Tuning | 1/32 | 0/28 |
| Held out | 3/33 | 1/27 |

Run it with `python tests/olc.py`.

These numbers are limited. The same development process wrote the cases and the rules, and there is no independent judge. Sentences are short and tested one by one; rates on long real documents were not measured.

## Limits

- Subject-object swaps go unnoticed: "Ali called Veli" and "Veli called Ali" look the same.
- Active-passive shifts and antonym swaps ("arttı" → "azaldı") are not caught.
- Classes are compared as present or absent, and negations only by odd or even count, so dropping one of two conditions or two negations may pass.
- A proper noun at the start of a sentence is missed unless it carries an apostrophe suffix.
- **"No difference" does not mean "same meaning".** A person should read important text.

## FAQ

**Is `turkcelint` an AI humanizer or detector bypass tool?**
No. It was not written to make text look human. It checks whether numbers, units, negation, conditions and certainty survive a rewrite.

**What does it miss?**
Subject-object swaps, active-passive shifts and antonym swaps. Exit code `0` means "no difference in the checked elements".

**Can I check a whole directory?**
Yes: `turkcelint source_dir output_dir`. Files with the same relative path are paired.

**What does it depend on?**
Only the Python standard library. No packages, API keys or internet. The `--git` mode calls the local `git` command.

## Contributing

If you tried one of the "untested" agents, or the lock gave a wrong result, fill in one of the [issue forms](https://github.com/vandrak/turkcelint/issues/new/choose). For code, see [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md). Citation details are in [CITATION.cff](CITATION.cff).

For prompt hooks that route Turkish requests to skills, the `metadata: turkce-tetik` field in `SKILL.md` carries the Turkish trigger phrases. Agents that do not know the field ignore it.

## Related projects

- [turkce-tetik](https://github.com/vandrak/turkce-tetik): a prompt hook that routes Turkish requests to the matching skill. turkcelint carries its Turkish triggers in the `metadata: turkce-tetik` field of its `SKILL.md` ("metni sadeleştir", "çeviri kokuyor", "anlamı bozmadan yeniden yaz"…). Install both for the same agent and that is all: turkce-tetik suggests turkcelint for these requests, with no extra setup. Without turkce-tetik, turkcelint works the same and the agent picks it from its description. Other agents ignore the field.
- [2gb-vram-llm-orchestrator](https://github.com/vandrak/2gb-vram-llm-orchestrator): running local models on a 2 GB VRAM GPU. turkcelint makes no model calls, so it can check text rewritten by a local model on the same machine.
- [hata-hafizasi-agent-memory](https://github.com/vandrak/hata-hafizasi-agent-memory): Local error memory for agents: records error, root cause and fix, shows them when the error returns.
- [oturum-devir-agent-handoff](https://github.com/vandrak/oturum-devir-agent-handoff): Lets another session or agent tool pick up where one stopped, through HANDOFF.md.
- [t3-orkestra-multi-agent](https://github.com/vandrak/t3-orkestra-multi-agent): Cost-aware multi-agent orchestration: delegation rules, fallback chains, plan check, worktree lanes.
- [skill-evrim-agent-skills](https://github.com/vandrak/skill-evrim-agent-skills): Drafts SKILL.md from evidence, lints it against the spec, secrets and links, and packs a versioned zip.
- [bayt-kanitli-re-reverse-engineering](https://github.com/vandrak/bayt-kanitli-re-reverse-engineering): Verifies agents' reverse-engineering claims (offsets, structs, checksums) against the file's bytes.
- [kisa-video-kurgu-ffmpeg-shorts](https://github.com/vandrak/kisa-video-kurgu-ffmpeg-shorts): Skill and CLI that edit vertical shorts (Shorts, Reels) with ffmpeg, no GPU needed.

## Author

Built by [Süleyman Arif Gürü](https://www.sektorpostasi.com/yazarlar/suleyman-arif-guru/), a digital marketing and SEO specialist. He writes about Turkish SEO, AI search and measurement on [Sektör Postası](https://www.sektorpostasi.com/); more tools at [github.com/vandrak](https://github.com/vandrak).

## License

[MIT License](LICENSE) © 2026 vandrak. You may use, modify and distribute the code, including commercially, as long as the copyright and license notice are kept. The software is provided "as is", without warranty.
