# Bearhug in an editor

`bearhug lsp` is a language server. An editor starts it, talks to it in the
Language Server Protocol over its input and output, and shows what it says.

What it gives:

- The mistakes in a file while you type: the ones `bearhug check` prints, each
  with the way to fix it. A mistake in a file that you `use` is shown in that
  file.
- The change itself, where there is only one that puts a mistake right, for the
  light bulb or the code actions of your editor.
- The type of what the cursor is on, written the way Bearhug writes types:
  `m/s`, `point in Camera`, `m/s in Base`, `Speed`. For a function it is its
  first line and the comment above it.
- Where a name is declared: a variable, a function, a type, a constant, a
  frame, a field. Also when that is in another file.

It checks the text that is in the editor, saved or not. There is nothing to
set up in a project. It has no completion, renaming or formatting.

How much it knows depends on how whole the program is. With a mistake inside
a function there are types up to the mistake in that function, and all of them
in the other functions. With a mistake in a declaration outside of the
functions, such as a field whose type doesn't exist, or with a mistake in the
grammar, such as a brace that is missing, it only finds the names that are
declared at the top of the files, until that is mended.

## VS Code

[vscode](vscode) is an extension with colours that starts `bearhug lsp` for you.
Its README says how to put it in.

## Neovim

Not tried. For Neovim 0.11 or newer, in `init.lua`:

```lua
vim.filetype.add({ extension = { bear = 'bearhug' } })
vim.lsp.config('bearhug', { cmd = { 'bearhug', 'lsp' }, filetypes = { 'bearhug' } })
vim.lsp.enable('bearhug')
```

`K` shows the type and `CTRL-]` goes to the declaration.

## Helix

Not tried. In `~/.config/helix/languages.toml`:

```toml
[language-server.bearhug]
command = "bearhug"
args = ["lsp"]

[[language]]
name = "bearhug"
scope = "source.bearhug"
file-types = ["bear"]
roots = []
comment-token = "//"
indent = { tab-width = 4, unit = "    " }
language-servers = ["bearhug"]
```

`space` `k` shows the type and `g` `d` goes to the declaration. There are no
colours: Helix takes those from a tree-sitter grammar, and Bearhug has none yet.

## Zed

Nothing yet. Zed takes a new language and its server from an extension, not
from a few lines of settings, and nobody has written one for Bearhug.

## Any other editor

The command is `bearhug lsp`, with nothing after it, for files that end in `.bear`.
It wants the whole text with each change, and says so when the editor asks
what it can do. Places are counted in UTF-16, which is what editors expect
unless they say otherwise.

`cargo test --test lsp` talks to it the way an editor does. Outside of that
test, only the VS Code extension has been run against it, and that without VS
Code: see its README.
