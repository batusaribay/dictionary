# dictionary

A Rust CLI for offline dictionary lookups

![dictionary in a terminal](preview.png)

## Why this exists

Looking up a word should not need a network, an account, or a browser. This
binary embeds a dictionary and answers instantly, so it works on a plane, in a
script, and in an offline shell.

## How it works

The WordNet 3.0 files are gzip-compressed and committed under `assets/wordnet/`.
`include_bytes!` embeds them in the binary, so the executable is self-contained
and needs no runtime data directory. On the first lookup, the index files are
decompressed once in memory and parsed into hash maps from lemma to synset
offsets, while the synset data file is decompressed once in memory and sliced
by byte offset.

A query is trimmed, lowercased, and normalized to WordNet's key format, with
spaces converted to underscores so phrases such as `ice cream` work. Exact
matches come first; WordNet exception lists and a small set of English suffix
rules otherwise handle plurals, past tenses, and contractions. Each synset
becomes a definition, examples, synonyms, and the useful relations from the
WordNet pointers: antonyms, hypernyms, hyponyms, entailments, similar to, and
also see. Text output shows at most 12 words per relation and says how many
were left out; `--json` carries the full list. `--pos` keeps one part of
speech, and `--exact` turns off the inflection fallback and suggestions.

When stdin is not a terminal, each non-empty line is one lookup; lines
starting with `#` are skipped, and `--suggest` stays off for batches to avoid
a full index search per line.

Output wraps to the terminal width, up to 100 columns, and is plain when
piped. On a terminal, headings and labels use the ANSI palette, except under
`--slow`, which drops color. `--no-wrap` keeps prose as authored instead.
Output goes to stdout by default. On a terminal it opens in `$PAGER`, or less
when it is unset; `--no-pager` keeps stdout plain, and `NO_PAGER` disables
paging for a session. `--slow` prints at 1200 characters per minute. `--speak`
reads the lookup aloud through a local Piper voice (`en_GB-jenny_dioco-medium`
by default) and cannot be combined with `--slow` or `--json`. JSON is available
for scripts. Nothing is fetched, cached, or sent anywhere.

## Usage

```text
dictionary [OPTIONS] [WORD]

Arguments:
  [WORD]  Word or phrase to look up

Options:
  -a, --all        Show every sense and example instead of the first 5 per part of speech
  -n, --limit <N>  Maximum senses per part of speech (default: 5)
      --json       Print JSON instead of formatted text (respects --limit)
      --pos <POS>  Only show one part of speech: noun, verb, adjective, or adverb
      --no-wrap    Do not wrap prose to the terminal width
      --suggest    Force spelling suggestions when reading several words
      --exact      Match the exact key only, without inflection fallback or suggestions
      --no-pager   Print to stdout instead of opening the pager
      --slow       Print output at 1200 characters per minute
      --speak      Read the lookup aloud with Piper
      --license    Print license information and exit
  -h, --help       Print help
  -V, --version    Print version
```

```bash
dictionary serendipity
dictionary "ice cream"
dictionary --all run
dictionary --pos verb run
dictionary --exact NASA
dictionary --json ephemeral
dictionary --speak serendipity
printf 'hello\nworld\n' | dictionary
printf 'hello\nworld\n' | dictionary --suggest
dictionary -
```

## Config

`~/.config/dictionary/config.toml`

```toml
limit = 5

# Set to false to keep prose on one line.
# wrap = false
```

## Installation

**Requirements:** Rust 1.88+, `git`, and
[Piper 1.9+ with an English voice](https://github.com/batusaribay/tools#speech-setup)
for `--speak`.

```bash
cargo install --git https://github.com/batusaribay/dictionary.git --locked
```

## License

This project is licensed under the [MIT License](LICENSE).
