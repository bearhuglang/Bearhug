#!/bin/sh
# Puts what the playground needs next to index.html: its scripts from play/, and
# the compiler as WebAssembly from the newest release. Vercel runs this, and so can
# you: `sh site/build.sh`, then `python3 -m http.server -d site`.
set -eu
cd "$(dirname "$0")"
mkdir -p play
cp ../play/start.js ../play/worker.js ../play/wasi.js play/
curl -fsSL -o bearhug.wasm https://github.com/bearhuglang/Bearhug/releases/latest/download/bearhug.wasm
# a file of WebAssembly starts with these four bytes, and an error page doesn't
[ "$(head -c 4 bearhug.wasm | od -An -tx1 | tr -d ' \n')" = 0061736d ]
echo "the site is in site/"
