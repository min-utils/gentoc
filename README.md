# gentoc

A fast Rust CLI that generates a Markdown Table of Contents from document files, with Unicode-aware anchor slug generation.

## Supported Formats

| Format | Extensions |
| --- | --- |
| AsciiDoc | `.adoc`, `.asciidoc` |
| EPUB | `.epub` |
| FictionBook | `.fb2` |
| HTML | `.html`, `.htm`, `.xhtml` |
| LaTeX | `.tex` |
| Markdown | `.md`, `.markdown`, `.mdown`, `.mkd`, `.mdx` |
| OpenDocument Text | `.odt` |
| Org-mode | `.org` |
| PDF | `.pdf` |
| PowerPoint | `.pptx` |
| reStructuredText | `.rst` |
| Typst | `.typ` |
| Word | `.docx` |

## Installation

### From source

```sh
cargo install --git https://github.com/min-utils/gentoc.git
```

Or build locally:

```sh
git clone https://github.com/min-utils/gentoc.git
cd gentoc
cargo build --release
```

The compiled binary will be available at `target/release/gentoc`.

## Usage

Print the Table of Contents to stdout:

```sh
gentoc document.md
```

Write the output to a file:

```sh
gentoc document.pdf -o TOC.md
```

### Example Output

```markdown
## TABLE OF CONTENTS

- [Introduction](#introduction)
  - [Installation](#installation)
    - [On Linux](#on-linux)
```

If no headings are found, `gentoc` prints a message to stderr and exits with status `0`.

## Shell Completions

Generate completion scripts for `bash`, `elvish`, `fish`, `powershell`, or `zsh`:

```sh
gentoc completions zsh > ~/.zfunc/_gentoc
gentoc completions bash > ~/.local/share/bash-completion/completions/gentoc
gentoc completions fish > ~/.config/fish/completions/gentoc.fish
```

A pre-generated Zsh completion file is also included at `completions/_gentoc`.

## License

[MIT](LICENSE)
