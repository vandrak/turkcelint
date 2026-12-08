<img src="docs/img/logo.svg" width="96" alt="turkcelint logo">

# turkcelint

**A zero-dependency Python CLI and AI agent skill that audits Turkish text edits for semantic drift** (numbers, units, dates, negation, modality and logic connectors).

[![Release](https://img.shields.io/github/v/release/vandrak/turkcelint)](https://github.com/vandrak/turkcelint/releases) [![License: MIT](https://img.shields.io/badge/license-MIT-blue)](LICENSE) ![Python 3.8+](https://img.shields.io/badge/python-3.8%2B-3776AB) ![Zero dependencies](https://img.shields.io/badge/dependencies-0-brightgreen) [![Agent Skill](https://img.shields.io/badge/Agent%20Skill-SKILL.md-8A2BE2)](https://agentskills.io/specification)

[Türkçe](README.md)

An AI "fixing" a text can turn "may" into "will", drop a negation or change a number. `turkcelint` compares source and output and reports those differences. No model calls, no network, Python standard library only.

![Example: the meaning lock reports 5 changes between a Turkish source and its rewrite](docs/img/overview.svg)

## Try it in 10 seconds

```bash
git clone https://github.com/vandrak/turkcelint && cd turkcelint
python skills/turkcelint/scripts/turkcelint.py examples/kaynak.txt examples/cikti.txt
```

```text
Anlam kilidi: 3 fark
- olumsuzluk: kaynakta ['alınmaz', 'alınmaz'] | çıktıda ['ücretsizdir']
- zorunluluk: kaynakta [] | çıktıda ['yapmalısınız']
- olasılık: kaynakta ['yapılabilir'] | çıktıda []
```

The source said applications "may be made"; the rewrite says they "must be made". "Will not be considered" became "will be reviewed". The output reads fluently and reverses two rules. A correct rewrite is in `examples/cikti-dogru.txt`; the same command reports no difference for it.

## Install with your AI agent

Paste this into your agent (Claude Code, Codex, Gemini CLI, Cursor…) as is:

```text
Install the turkcelint skill from https://github.com/vandrak/turkcelint on this machine.
1. If you are Claude Code, run:
   claude plugin marketplace add vandrak/turkcelint
   claude plugin install turkcelint@turkcelint
   Otherwise clone the repository to a temporary folder and run `python kur.py` inside it;
   show me what it will do, and after I approve, install with `python kur.py --yaz`
   (add `--hedef <name>` for Antigravity, Hermes, Copilot, Cline or Kiro).
2. Verify: if you have not cloned the repository yet, clone it to a temporary folder; inside it,
   python skills/turkcelint/scripts/turkcelint.py examples/kaynak.txt examples/cikti.txt
   should print "3 fark" and exit with code 1. Try `python3` or `py -3` if `python` is missing.
3. Tell me what you installed where, and whether I need to restart the session.
```

After that, ask for a Turkish rewrite as usual ("bu metni anlamını bozmadan sadeleştir"). Summary for agents: [llms.txt](llms.txt).

## Install

turkcelint is an [Agent Skills](https://agentskills.io/specification) skill (`skills/turkcelint/SKILL.md`) plus a single-file Python script. It works in any agent that reads SKILL.md; the script needs only Python 3.

### Quick install (most agents)

```bash
git clone https://github.com/vandrak/turkcelint
cd turkcelint
python kur.py                 # dry run: shows what it would do
python kur.py --yaz           # copies to ~/.agents/skills/turkcelint
python kur.py --hepsi --yaz   # every agent skills folder found on this machine
```

`~/.agents/skills` is the shared path. An existing copy is moved to `~/.turkcelint-yedek/` first.

### Per agent

| Agent | Install | Status |
|---|---|---|
| Claude Code | `/plugin marketplace add vandrak/turkcelint`, then `/plugin install turkcelint@turkcelint` | tested |
| Codex CLI | `python kur.py --yaz` (`~/.agents/skills`) | per docs, untested |
| Gemini CLI | `gemini extensions install https://github.com/vandrak/turkcelint` or `python kur.py --yaz` | per docs, untested |
| Antigravity (agy) | `python kur.py --hedef antigravity --yaz` | per docs, untested |
| OpenCode | `python kur.py --yaz` | per docs, untested |
| Hermes Agent | `python kur.py --hedef hermes --yaz` | per docs, untested |
| Cursor, Amp, Goose, Qwen Code, Factory Droid, Windsurf/Devin, Roo, Kilo | `python kur.py --yaz` | per docs, untested |
| GitHub Copilot | `python kur.py --hedef copilot --yaz` | per docs, untested |
| Cline | `python kur.py --hedef cline --yaz` | per docs, untested |
| Kiro | `python kur.py --hedef kiro --yaz` (Kiro CLI 3.7.1+ also reads `~/.agents/skills`) | per docs, untested |
| Aider and agents without skills | CLI + one line in your instructions file | manual |

"Per docs" rows are based on each agent's December 2026 documentation and were not run in those agents for this release. Please open an issue if something breaks.

## CLI

```bash
python skills/turkcelint/scripts/turkcelint.py source.txt output.txt --json
# or as an installed command
pipx install git+https://github.com/vandrak/turkcelint
uvx --from git+https://github.com/vandrak/turkcelint turkcelint source.txt output.txt
```

Use `python3` if `python` is not available. For an agent without skill support, add to `AGENTS.md` / `CONVENTIONS.md`: "after rewriting Turkish text, run `turkcelint source.txt output.txt --json` and fix any reported difference".

Exit codes: `0` no difference, `1` difference found, `2` usage or read error. Messages are in Turkish.

Blocking checks: numbers and units, dates, URLs, code, proper nouns, negation, condition, obligation, possibility, quantifiers, approximation, restriction, contrast, min/max, before/after, gross/net. Length ratio and sentence count are warnings only.

## Measurement

110 hand-written sentence pairs, 31 of them correct rewrites with Turkish suffix or consonant changes.

| Set | False alarms | Missed meaning changes |
|---|---|---|
| Tuning | 1/30 | 0/26 |
| Held out | 3/30 | 1/24 |

The same development process wrote the cases and the rules; there is no independent annotator. Rates on long real-world texts are unmeasured.

## Limits

It does not catch swapped subject and object, active/passive shifts or antonym substitution. A passing result does **not** mean the meaning is unchanged. It is not a tool for evading AI detectors.

## FAQ

**Is `turkcelint` an AI humanizer or detector bypass tool?**
No. It checks whether numbers, units, dates, negation, modality and logic connectors survive an edit.

**What does it miss?**
Swapped subject and object, active/passive shifts and antonym changes. Exit code `0` means no drift in the checked classes, not identical meaning.

**What are the measured error rates?**
On the held-out split of 110 hand-written sentence pairs: 3/30 false alarms and 1/24 missed changes. Cases and rules were written in the same development pass. Long real-world texts are not benchmarked.

## Contributing

If you ran it on an agent marked "not tested", or the lock gave a wrong result, fill in one of the [issue forms](https://github.com/vandrak/turkcelint/issues/new/choose). For code, see [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md). Citation details are in [CITATION.cff](CITATION.cff).

## Related projects

- [turkce-tetik](https://github.com/vandrak/turkce-tetik): a prompt hook that routes Turkish requests to the matching skill. turkcelint carries its Turkish triggers in the `metadata: turkce-tetik` field of its `SKILL.md` ("metni sadeleştir", "çeviri kokuyor", "anlamı bozmadan yeniden yaz"…). Install both for the same agent and that is all: turkce-tetik suggests turkcelint for these requests, with no extra setup. Without turkce-tetik, turkcelint works the same and the agent picks it from its description. Other agents ignore the field.
- [2gb-vram-llm-orchestrator](https://github.com/vandrak/2gb-vram-llm-orchestrator): running local models on a 2 GB VRAM GPU. turkcelint makes no model calls, so it can check text rewritten by a local model on the same machine.

## Author

Built by [Süleyman Arif Gürü](https://www.sektorpostasi.com/yazarlar/suleyman-arif-guru/), a digital marketing and SEO specialist. He writes about Turkish SEO, AI search and measurement on [Sektör Postası](https://www.sektorpostasi.com/); more tools at [github.com/vandrak](https://github.com/vandrak).

## License

[MIT License](LICENSE) © 2026 vandrak. You may use, modify and distribute the code, including commercially, as long as the copyright and license notice are kept. The software is provided "as is", without warranty.
