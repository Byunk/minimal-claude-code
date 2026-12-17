# minimal-claude-code

A minimalist's claude code setup.

## Installation

Run this command in claude code 2.1.275 or later:

```
/plugin install minimal-claude-code --marketplace Byunk/minimal-claude-code
```

## Benchmarks

### `researcher`

Answers one research question on a public topic.

| model      | effort | correct |  cost | time |
| ---------- | ------ | ------: | ----: | ---: |
| haiku-5-5  | low    |     72% | $0.04 |  35s |
| haiku-5-5  | medium |     88% | $0.06 |  57s |
| sonnet-5-5 | low    |     85% | $0.32 |  98s |
| sonnet-5-5 | medium |     90% | $0.35 | 115s |

### `experimenter`

Answers one question about how a program or system behaves, by running the smallest experiment that settles it.

| model      | effort | correct |   cost | time |
| ---------- | ------ | ------: | -----: | ---: |
| haiku-5-5  | low    |     97% | $0.003 |  19s |
| haiku-5-5  | medium |     99% | $0.004 |  24s |
| sonnet-5-5 | low    |    100% |  $0.06 |  63s |
| sonnet-5-5 | medium |    100% |  $0.07 | 132s |
