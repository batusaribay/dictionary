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
WordNet pointers: antonyms, hypernyms, hyponyms, similar to, and also see. Text
output shows at most 12 words per relation and says how many were left out;
`--json` carries the full list. `--pos` keeps one part of speech, and `--exact`
turns off the inflection fallback and suggestions.

Output wraps to the terminal width, up to 100 columns, and stays plain text.
Output goes to stdout by default. `--pager` uses `$PAGER`, or less when it is
unset, and `--slow` prints at 1200 characters per minute. The two flags are
mutually exclusive. JSON is available for scripts. Nothing is fetched, cached,
or sent anywhere.

## Usage

```text
dictionary [OPTIONS] [WORD]

Arguments:
  [WORD]  Word or phrase to look up

Options:
  -a, --all           Show every sense and example instead of the first 5 per part of speech
  -n, --limit <N>     Maximum senses per part of speech (default: 5)
      --json          Print JSON instead of formatted text (respects --limit)
      --pos <POS>     Only show noun, verb, adjective, or adverb
      --suggest       Force spelling suggestions when reading several words
      --exact         Match the exact key only, without fallback or suggestions
      --pager         Page output through $PAGER, or less
      --slow          Print output at 1200 characters per minute
      --license       Print license information and exit
  -h, --help          Print help
  -V, --version       Print version
```

```bash
dictionary serendipity
dictionary "ice cream"
dictionary --all run
dictionary --pos verb run
dictionary --exact NASA
dictionary --json ephemeral
printf 'hello\nworld\n' | dictionary
printf 'hello\nworld\n' | dictionary --suggest
dictionary -
```

## Notes

When stdin is not a terminal, each non-empty line is one lookup, so word lists
can be piped in. With `--json`, one word prints an object and several words
print an array. Pass `-` as the word to read stdin even when a terminal is
attached.

Suggestions are off when several words are read at once, because a long list of
misspellings would pay for a search of the whole index on every line. Pass
`--suggest` to turn them back on for batch input.

Every run decompresses the bundled WordNet files, so a cold lookup takes around
150 ms; a batch pays that cost once.

## Config

Optional. Reads `~/.config/dictionary/config.toml` if present, or
`%APPDATA%\dictionary\config.toml` on Windows. Flags override the file;
defaults apply otherwise.

```toml
limit = 5
```

## Installation

**Requirements:** Rust 1.88+ and `git`.

```bash
cargo install --git https://github.com/batusaribay/dictionary.git --locked
```

## License

This project is licensed under the [MIT License](LICENSE).
