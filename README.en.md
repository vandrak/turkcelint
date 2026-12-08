<img src="docs/img/logo.svg" width="96" alt="turkcelint logo">

# turkcelint

**A zero-dependency Python CLI and AI agent skill that audits Turkish text edits for semantic drift** (numbers, units, dates, negation, modality and logic connectors).

[Türkçe](README.md)

An AI "fixing" a text can turn "may" into "will", drop a negation or change a number. `turkcelint` compares source and output and reports those differences. No model calls, no network, Python standard library only.

![Example: the meaning lock reports 5 changes between a Turkish source and its rewrite](docs/img/overview.svg)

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

## Related projects

- [turkce-tetik](https://github.com/vandrak/turkce-tetik): a prompt hook that routes Turkish requests to the matching skill. turkcelint carries its Turkish triggers in the `metadata: turkce-tetik` field of its `SKILL.md` ("metni sadeleştir", "çeviri kokuyor", "anlamı bozmadan yeniden yaz"…). Install both for the same agent and that is all: turkce-tetik suggests turkcelint for these requests, with no extra setup. Without turkce-tetik, turkcelint works the same and the agent picks it from its description. Other agents ignore the field.
- [2gb-vram-llm-orchestrator](https://github.com/vandrak/2gb-vram-llm-orchestrator): running local models on a 2 GB VRAM GPU. turkcelint makes no model calls, so it can check text rewritten by a local model on the same machine.

## License

[MIT License](LICENSE) © 2026 vandrak. You may use, modify and distribute the code, including commercially, as long as the copyright and license notice are kept. The software is provided "as is", without warranty.
