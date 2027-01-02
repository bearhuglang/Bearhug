# Bearhug for VS Code

Colours for `.bear` files, and what the compiler says about a file while you
type, underlined where the mistake is. The line that says how to fix it comes
with it. Where there is only one change that puts it right, it is behind the
light bulb (`Ctrl+.`), and one click makes it.

With the mouse on a name you see its type, with its unit and its frame, and for
a function its first line and the comment above it. "Go to Definition" goes to
where a name is declared, also when that is in a file you `use`. "Format
Document" puts the file into the one layout of `bearhug fmt`.

For all of this it starts `bearhug lsp`, so `bearhug` has to be on your path, or the
setting `bearhug.path` has to say where it is. Load the window again after you
change that setting.

It is not in the marketplace yet. To use it, copy this folder into the folder
where VS Code keeps its extensions, and start VS Code again:

```sh
cp -r editors/vscode ~/.vscode/extensions/bearhug-lang.bearhug-0.3.0
```

Three commands are in the command palette: `Bearhug: Run the tests of this file`,
`Bearhug: Show what the robot does in the tests`, which opens a chart of every
sensor and motor next to your program, and `Bearhug: Show the guide`.

`node editors/vscode/test.js target/release/bearhug` tries the colours, and the
rest against the real `bearhug lsp`, without the editor: a few objects stand in
for VS Code. That is how it has been tried so far. It has not been opened in VS
Code itself yet.
