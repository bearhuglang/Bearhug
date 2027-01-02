// Shows what bearhug says about a file. With `bearhug lsp` that is while you type,
// with the type of what the mouse is on and the way to where a name is
// declared. An older bearhug has no `lsp`: then `bearhug check` runs each time a file
// is opened or saved, and that is all.
const vscode = require('vscode');
const path = require('path');
const { execFile } = require('child_process');
const { mistakes } = require('./mistakes');
const { Client } = require('./client');

function bearhug() {
    return vscode.workspace.getConfiguration('bearhug').get('path') || 'bearhug';
}

let client = null;

function activate(context) {
    const shown = vscode.languages.createDiagnosticCollection('bearhug');
    // a mistake can be in a file that this one uses, so remember where each check put some
    const places = new Map();
    let told = false;

    function check(doc) {
        const file = doc.uri.fsPath;
        execFile(bearhug(), ['check', '--json', file], { cwd: path.dirname(file), timeout: 30000 }, (error, stdout, stderr) => {
            if (error && error.code === 'ENOENT') {
                if (!told) {
                    told = true;
                    vscode.window.showWarningMessage("Bearhug: can't find the `bearhug` program. Put it on your path, or say where it is in the setting `bearhug.path`.");
                }
                return;
            }
            const byFile = new Map([[file, []]]);
            for (const m of mistakes(stderr + '\n' + stdout)) {
                const range = new vscode.Range(m.start.line, m.start.col, m.end.line, m.end.col);
                const d = new vscode.Diagnostic(range, m.text, vscode.DiagnosticSeverity.Error);
                d.source = 'bearhug';
                d.code = m.code;
                if (!byFile.has(m.file)) byFile.set(m.file, []);
                byFile.get(m.file).push(d);
            }
            for (const old of places.get(file) || []) {
                if (!byFile.has(old)) shown.delete(vscode.Uri.file(old));
            }
            places.set(file, [...byFile.keys()]);
            for (const [f, list] of byFile) shown.set(vscode.Uri.file(f), list);
        });
    }

    function forget(doc) {
        for (const f of places.get(doc.uri.fsPath) || []) shown.delete(vscode.Uri.file(f));
        places.delete(doc.uri.fsPath);
    }

    const mine = (doc) => doc.languageId === 'bearhug' && doc.uri.scheme === 'file';
    const range = (r) => new vscode.Range(r.start.line, r.start.character, r.end.line, r.end.character);

    let serving = false;
    const server = new Client(
        bearhug(),
        (method, params) => {
            if (method !== 'textDocument/publishDiagnostics') return;
            const list = params.diagnostics.map((m) => {
                // what builds and only looks odd is no error, and what nobody uses is grey
                const odd = m.severity > 1;
                const d = new vscode.Diagnostic(range(m.range), m.message, vscode.DiagnosticSeverity[odd ? 'Information' : 'Error']);
                if (m.tags && m.tags.includes(1)) d.tags = [vscode.DiagnosticTag.Unnecessary];
                d.source = 'bearhug';
                d.code = m.code;
                return d;
            });
            shown.set(vscode.Uri.parse(params.uri), list);
        },
        () => {
            // it was there and is gone: the old way, with what is on the disk
            if (!serving) return;
            serving = false;
            shown.clear();
            vscode.window.showWarningMessage('Bearhug: `bearhug lsp` has stopped. Until the window is loaded again, mistakes are shown each time a file is saved.');
            vscode.workspace.textDocuments.filter(mine).forEach(check);
        }
    );
    client = server;
    const ready = server.ask('initialize', { processId: process.pid, rootUri: null, capabilities: {} }).then((answer) => {
        serving = !!answer;
        if (serving) server.tell('initialized', {});
    });

    // What happens to a file goes to the server if there is one, in the order
    // it happened, and else the old way.
    const either = (withServer, without) => (doc) => {
        if (mine(doc)) ready.then(() => (serving ? withServer(doc) : without && without(doc)));
    };
    const name = (doc) => ({ uri: doc.uri.toString() });
    const opened = either((doc) => server.tell('textDocument/didOpen', { textDocument: { ...name(doc), languageId: 'bearhug', version: doc.version, text: doc.getText() } }), check);
    // the whole text each time: these files are small
    const changed = either((doc) => server.tell('textDocument/didChange', { textDocument: { ...name(doc), version: doc.version }, contentChanges: [{ text: doc.getText() }] }));
    const saved = either((doc) => server.tell('textDocument/didSave', { textDocument: name(doc) }), check);
    const closed = either((doc) => server.tell('textDocument/didClose', { textDocument: name(doc) }), forget);
    const asks = (method, doc, at) => ready.then(() => (serving ? server.ask(method, { textDocument: name(doc), position: { line: at.line, character: at.character } }) : null));

    context.subscriptions.push(
        shown,
        vscode.workspace.onDidOpenTextDocument(opened),
        vscode.workspace.onDidChangeTextDocument((change) => changed(change.document)),
        vscode.workspace.onDidSaveTextDocument(saved),
        vscode.workspace.onDidCloseTextDocument(closed),
        vscode.languages.registerHoverProvider('bearhug', {
            provideHover: (doc, at) => asks('textDocument/hover', doc, at).then((r) => (r ? new vscode.Hover(new vscode.MarkdownString(r.contents.value), r.range && range(r.range)) : null)),
        }),
        vscode.languages.registerDefinitionProvider('bearhug', {
            provideDefinition: (doc, at) => asks('textDocument/definition', doc, at).then((r) => (r ? new vscode.Location(vscode.Uri.parse(r.uri), range(r.range)) : null)),
        }),
        // the changes that are known to put a mistake right, behind the light bulb
        vscode.languages.registerCodeActionsProvider(
            'bearhug',
            {
                provideCodeActions: (doc, at) =>
                    ready
                        .then(() => (serving ? server.ask('textDocument/codeAction', { textDocument: name(doc), range: { start: { line: at.start.line, character: at.start.character }, end: { line: at.end.line, character: at.end.character } }, context: { diagnostics: [] } }) : null))
                        .then((list) =>
                            (list || []).map((a) => {
                                const action = new vscode.CodeAction(a.title, vscode.CodeActionKind.QuickFix);
                                action.edit = new vscode.WorkspaceEdit();
                                for (const [file, edits] of Object.entries(a.edit.changes)) for (const e of edits) action.edit.replace(vscode.Uri.parse(file), range(e.range), e.newText);
                                action.isPreferred = a.isPreferred;
                                // the mistake it is for, as it is shown here
                                const r = range(a.diagnostics[0].range);
                                action.diagnostics = (shown.get(doc.uri) || []).filter((d) => d.range.isEqual(r) && d.message === a.diagnostics[0].message);
                                return action;
                            })
                        ),
            },
            { providedCodeActionKinds: [vscode.CodeActionKind.QuickFix] }
        ),
        vscode.languages.registerDocumentFormattingEditProvider('bearhug', {
            // `bearhug fmt -` takes the text as it is in the editor, and gives it back in the one layout
            provideDocumentFormattingEdits: (doc) =>
                new Promise((done) => {
                    const text = doc.getText();
                    const child = execFile(bearhug(), ['fmt', '-'], { timeout: 10000, maxBuffer: 64 << 20 }, (error, stdout) => {
                        if (error || stdout === text) return done([]);
                        const last = text.split('\n');
                        done([vscode.TextEdit.replace(new vscode.Range(0, 0, last.length - 1, last[last.length - 1].length), stdout)]);
                    });
                    child.stdin.on('error', () => {});
                    child.stdin.end(text);
                }),
        }),
        vscode.commands.registerCommand('bearhug.test', () => {
            const doc = vscode.window.activeTextEditor && vscode.window.activeTextEditor.document;
            if (!doc || doc.languageId !== 'bearhug') return;
            doc.save().then(() => {
                const terminal = vscode.window.terminals.find((t) => t.name === 'bearhug test') || vscode.window.createTerminal('bearhug test');
                terminal.show(true);
                terminal.sendText(`"${bearhug()}" test "${doc.uri.fsPath}"`);
            });
        }),
        vscode.commands.registerCommand('bearhug.draw', () => {
            const doc = vscode.window.activeTextEditor && vscode.window.activeTextEditor.document;
            if (!doc || doc.languageId !== 'bearhug') return;
            doc.save().then(() => {
                execFile(bearhug(), ['draw', '--svg', doc.uri.fsPath], { cwd: path.dirname(doc.uri.fsPath), timeout: 60000, maxBuffer: 64 << 20 }, (error, stdout, stderr) => {
                    // a test that failed is in the picture, too
                    if (!stdout.startsWith('<svg')) return vscode.window.showWarningMessage(`Bearhug: ${stderr.trim().split('\n')[0] || "can't run `bearhug draw`."}`);
                    const panel = vscode.window.createWebviewPanel('bearhug.draw', `${path.basename(doc.uri.fsPath)}: what the robot does`, vscode.ViewColumn.Beside, {});
                    panel.webview.html = `<!doctype html><meta charset="utf-8"><style>body{margin:0;background:#15120f}svg{display:block;width:100%;height:auto}</style>${stdout}`;
                });
            });
        }),
        vscode.commands.registerCommand('bearhug.guide', () => {
            execFile(bearhug(), ['guide'], { maxBuffer: 4 << 20 }, (error, stdout) => {
                if (error) return vscode.window.showWarningMessage("Bearhug: can't run `bearhug guide`.");
                vscode.workspace.openTextDocument({ content: stdout, language: 'markdown' }).then((d) => vscode.window.showTextDocument(d));
            });
        })
    );
    vscode.workspace.textDocuments.forEach(opened);
}

// The server's exit code, when it has ended.
function deactivate() {
    const server = client;
    client = null;
    return server ? server.stop() : undefined;
}

module.exports = { activate, deactivate };
