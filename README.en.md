<img src="docs/img/logo.svg" width="96" alt="turkcelint logo">

# turkcelint

**A zero-dependency Python CLI and AI agent skill that audits Turkish text edits for semantic drift** (numbers, units, dates, negation, modality and logic connectors).

[Türkçe](README.md)

An AI "fixing" a text can turn "may" into "will", drop a negation or change a number. `turkcelint` compares source and output and reports those differences. No model calls, no network, Python standard library only.

![Example: the meaning lock reports 5 changes between a Turkish source and its rewrite](docs/img/overview.svg)

## Install

### Claude Code plugin (recommended)

```text
/plugin install turkcelint --marketplace vandrak/turkcelint
```

Answer `y` to add the marketplace, then pick a scope. The script needs Python 3 and nothing else.

### Manual install

Copy `skills/turkcelint` into your agent's skill folder:

```bash
git clone https://github.com/vandrak/turkcelint
cp -r turkcelint/skills/turkcelint ~/.claude/skills/    # Claude Code
cp -r turkcelint/skills/turkcelint ~/.agents/skills/    # agents reading ~/.agents/skills (e.g. Codex)
```

## CLI

```bash
python skills/turkcelint/scripts/kilit.py source.txt output.txt --json
```

Use `python3` if `python` is not available.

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

## Credits

Inspired by [yomiyasu](https://github.com/nanaism/yomiyasu), a Japanese writing skill. Independent project, not an official port; no code or text was copied.

## License

MIT
