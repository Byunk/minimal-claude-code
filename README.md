# minimal-claude-code

A minimalist's claude code setup.

This plugin is for developers who still read and write code every day. It gives you faster, more efficient context management in your conversations. You don't have to decide whether to use a skill or an agent; Claude decides for you, right in your own workflow.

## Installation

Paste this prompt into claude code:

```text
Install the minimal-claude-code plugin by running `claude plugin install minimal-claude-code --marketplace Byunk/minimal-claude-code`. If that fails because `--marketplace` isn't recognized, update Claude Code with `claude update` and try again. Once it's installed, tell me to run `/reload-plugins`.
```

Or run this command in claude code 2.1.275 or later:

```
/plugin install minimal-claude-code --marketplace Byunk/minimal-claude-code
```

## Catalog

| Name           | Type  | Description                                                                                                     | Benchmark                |
| -------------- | ----- | --------------------------------------------------------------------------------------------------------------- | ------------------------ |
| `researcher`   | agent | Answers one research question on a public topic.                                                                | [results](#researcher)   |
| `experimenter` | agent | Answers one question about how a program or system behaves, by running the smallest experiment that settles it. | [results](#experimenter) |
| `git-add`      | skill | Stages the changes for one file or task, and suggests a commit subject.                                         | —                        |

## Benchmarks

### `researcher`

| model      | effort | correct |  cost | time |
| ---------- | ------ | ------: | ----: | ---: |
| haiku-5-5  | low    |     72% | $0.04 |  35s |
| haiku-5-5  | medium |     88% | $0.06 |  57s |
| sonnet-5-5 | low    |     85% | $0.32 |  98s |
| sonnet-5-5 | medium |     90% | $0.35 | 115s |

### `experimenter`

| model      | effort | correct |   cost | time |
| ---------- | ------ | ------: | -----: | ---: |
| haiku-5-5  | low    |     97% | $0.003 |  19s |
| haiku-5-5  | medium |     99% | $0.004 |  24s |
| sonnet-5-5 | low    |    100% |  $0.06 |  63s |
| sonnet-5-5 | medium |    100% |  $0.07 | 132s |
