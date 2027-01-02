// Tries bearhug.wasm the way the page runs it: `node play/test.mjs path/to/bearhug.wasm`.
// Every run goes through start.js, worker.js and wasi.js, the files the page
// loads. Only the browser around them is stood in for: its Worker is made
// from node's.
//
// At the end every case in tests/cases runs through bearhug.wasm too, so that the
// language is the same in a browser as it is on a computer.
import assert from 'node:assert';
import { readFileSync, readdirSync } from 'node:fs';
import { availableParallelism } from 'node:os';
import { runInThisContext } from 'node:vm';
import { Worker, isMainThread, parentPort } from 'node:worker_threads';

// a file of the page, loaded the way a browser loads a script
const load = (file) => runInThisContext(readFileSync(new URL(file, import.meta.url), 'utf8'), { filename: file });

if (!isMainThread) {
    // in the worker: what a browser gives one, and then the page's worker.js
    globalThis.self = globalThis;
    globalThis.importScripts = load;
    globalThis.postMessage = (m) => parentPort.postMessage(m);
    parentPort.on('message', (data) => globalThis.onmessage({ data }));
    load('worker.js');
} else {
    await main();
}

async function main() {
    load('start.js');
    load('examples.js');

    const wasm = process.argv[2];
    if (!wasm) {
        console.error('which bearhug.wasm? `node play/test.mjs target/wasm32-wasip1/release/bearhug.wasm`');
        process.exit(2);
    }
    const module = new WebAssembly.Module(readFileSync(wasm));

    class PageWorker {
        constructor() {
            // about the stack that a browser gives a worker
            this.w = new Worker(new URL(import.meta.url), { resourceLimits: { stackSizeMb: 1 } });
            this.w.on('message', (data) => this.onmessage && this.onmessage({ data }));
            this.w.on('error', (e) => this.onerror && this.onerror(e));
        }
        postMessage(m) {
            this.w.postMessage(m);
        }
        terminate() {
            this.w.terminate();
        }
    }

    // One press of a button: what was printed, in the order it came, and how it ended.
    function bearhug(args, files, more = {}) {
        return new Promise((done) => {
            const job = { worker: () => new PageWorker(), module, args, files, seconds: 5, most: 1 << 18, ...more };
            const got = { out: '', err: '', all: '' };
            job.write = (fd, text) => {
                got[fd === 1 ? 'out' : 'err'] += text;
                got.all += text;
            };
            job.done = (result) => done({ ...got, ...result, note: bearhugNote(result, job, got.all !== '') });
            const stop = bearhugStart(job);
            if (more.stopAfter) setTimeout(stop, more.stopAfter);
        });
    }

    const text = (...lines) => lines.join('\n') + '\n';
    // "a b c" cut at " " is ["a", "b c"]
    const cut = (s, at) => (s.includes(at) ? [s.slice(0, s.indexOf(at)), s.slice(s.indexOf(at) + at.length)] : [s, '']);
    const example = (file) => readFileSync(new URL(`examples/${file}`, import.meta.url), 'utf8');
    const tried = [];
    const failed = [];
    async function it(name, body) {
        try {
            await body();
            tried.push(name);
        } catch (e) {
            failed.push(name);
            console.error(`FAIL  ${name}\n${e.message}\n`);
        }
    }

    // ---- the examples of the page ----

    await it('the page offers exactly the programs in play/examples', () => {
        assert.deepStrictEqual(bearhugExamples.map((e) => e.file).sort(), readdirSync(new URL('examples', import.meta.url)).sort());
        for (const e of bearhugExamples) assert.ok(['run', 'test', 'check'].includes(e.press) && e.title && e.about, e.file);
    });

    const shows = {
        'pump.bear': {
            code: 0,
            all: text(
                'ok    the pump stops when the lid opens',
                'ok    it stops when the level sensor goes quiet',
                "ok    it doesn't start without water",
                '',
                '3 passed, 0 failed',
            ),
        },
        'typo.bear': {
            code: 1,
            all: text(
                "error[D047]: this line does nothing: its value isn't used",
                ' --> typo.bear:8:24',
                '  |',
                '8 |         if left < 1m { speed == 0m/s }',
                '  |                        ^^^^^^^^^^^^^',
                '  = fix: `==` compares. To give `speed` a new value, write `speed = ...`',
                '',
                '1 mistake. `bearhug explain D047` says more',
            ),
        },
        'units.bear': {
            code: 1,
            all: text(
                'error[D011]: expected `N`, found `float`',
                ' --> units.bear:9:10',
                '  |',
                '9 |     burn(4.45, 1s)',
                '  |          ^^^^',
                '  = fix: a plain number has no unit. Write one, for example `1N`',
                '',
                'error[D020]: 400deg is outside `Elbow`, which goes from -90deg to 90deg',
                '  --> units.bear:21:10',
                '   |',
                '21 |     turn(400deg)',
                '   |          ^^^^^^',
                '',
                '2 mistakes. `bearhug explain D011` says more',
            ),
        },
        'airlock.bear': {
            code: 1,
            all: text(
                'error[D030]: `never inner && outer` can happen in `Airlock`',
                '  --> airlock.bear:16:11',
                '   |',
                '16 |     never inner && outer',
                '   |           ^^^^^^^^^^^^^^',
                '   = shortest way there:',
                '       start: inner = false, outer = false',
                '       1. open_inner -> inner = true',
                '       2. open_outer -> outer = true',
                '',
                '1 mistake. `bearhug explain D030` says more',
            ),
        },
        'lift.bear': {
            code: 0,
            all: text('ok    it gets there, and stops', 'ok    the rule stops it at the top', '', '2 passed, 0 failed'),
        },
        'maps.bear': {
            code: 0,
            all: text('left: 3', 'up: 1', '["left": 3, "up": 1] 2 0', 'double(4) = 8', 'add5(4) = 9', '[20, 30]'),
        },
        'hello.bear': {
            code: 0,
            all: text('the arm reaches 0.405 m'),
        },
    };

    for (const e of bearhugExamples) {
        await it(`${e.file}: ${e.press}`, async () => {
            const want = shows[e.file];
            assert.ok(want, 'nothing here says what it shows');
            const r = await bearhug([e.press, e.file], { [e.file]: example(e.file) });
            assert.strictEqual(r.all, want.all);
            assert.strictEqual(r.code, want.code);
            assert.strictEqual(r.note, null);
        });
        await it(`${e.file}: laid out the way \`bearhug fmt\` does`, async () => {
            const r = await bearhug(['fmt', '--check', e.file], { [e.file]: example(e.file) });
            assert.deepStrictEqual([r.all, r.code], ['', 0]);
        });
    }

    // the comments in two of them say how to fix the program, and what to press then
    await it('units.bear: fixed as its comments say, it runs', async () => {
        const fixed = example('units.bear').replace('burn(4.45, 1s)', 'burn(4.45N, 1s)').replace('turn(400deg)', 'turn(Elbow.clamp(400deg))');
        const r = await bearhug(['run', 'units.bear'], { 'units.bear': fixed });
        assert.deepStrictEqual([r.all, r.code], [text('a push of 4.45 newton seconds', 'turning to 90.0 degrees'), 0]);
    });
    await it('typo.bear: with one `=` it stops', async () => {
        const r = await bearhug(['run', 'typo.bear'], { 'typo.bear': example('typo.bear').replace('speed == 0m/s', 'speed = 0m/s') });
        assert.deepStrictEqual([r.all.trim().split('\n').pop(), r.code], ['0 m to the wall, going 0 m/s', 0]);
    });
    await it('airlock.bear: fixed as its comment says, it runs', async () => {
        const fixed = example('airlock.bear').replace('on open_outer { outer = true }', 'on open_outer when !inner { outer = true }');
        assert.notStrictEqual(fixed, example('airlock.bear'));
        const r = await bearhug(['run', 'airlock.bear'], { 'airlock.bear': fixed });
        assert.deepStrictEqual([r.all, r.code], [text('inner true, outer false, the outer door opened: false'), 0]);
    });

    // ---- what the buttons can meet ----

    await it('the version is the first thing `bearhug` prints by itself', async () => {
        const version = /^version = "(.+)"$/m.exec(readFileSync(new URL('../Cargo.toml', import.meta.url), 'utf8'))[1];
        const r = await bearhug([], {});
        assert.strictEqual(r.err.split('\n')[0], `bearhug ${version}`);
        assert.strictEqual(r.code, 1);
    });

    const pump = text(
        'type Power = 0..=100',
        '',
        'sensor fn lid_closed() -> bool',
        'sensor fn water_level() -> cm? fresh 500ms',
        '',
        'motor fn set_pump(power: Power)',
        '    when power == 0 || lid_closed()',
        '    when power == 0 || water_level() > 5cm',
        '    off 0',
        '',
    );

    await it('a test that fails, one that reads a sensor it was not given, and one that passes', async () => {
        const program =
            pump +
            text(
                'test "the pump keeps running with the lid open" {',
                '    given lid_closed() = true',
                '    given water_level() = 12cm',
                '    assert set_pump(60)',
                '    given lid_closed() = false',
                '    sleep(10ms)',
                '    assert sent(set_pump) == 60',
                '}',
                '',
                'test "a sensor nobody gave a reading" {',
                '    given lid_closed() = true',
                '    assert set_pump(60)',
                '}',
                '',
                'test "this one passes" {',
                '    given lid_closed() = true',
                '    given water_level() = 12cm',
                '    assert set_pump(60)',
                '}',
            );
        const r = await bearhug(['test', 'pump.bear'], { 'pump.bear': program });
        assert.strictEqual(
            r.all,
            text(
                '  pump.bear:17: assert sent(set_pump) == 60',
                '    left:  0',
                '    right: 60',
                'FAIL  the pump keeps running with the lid open',
                '  water_level: this test gave it no reading. Write `given water_level() = ...` first',
                'FAIL  a sensor nobody gave a reading',
                'ok    this one passes',
                '',
                '1 passed, 2 failed',
                '',
                'no test made these rules stop their motor:',
                '  pump.bear:8  when power == 0 || water_level() > 5cm',
            ),
        );
        assert.strictEqual(r.code, 1);
    });

    await it('a panic, after what was printed before it', async () => {
        const program = text('fn main() {', '    let xs = [1, 2, 3]', '    var i = 0', '    while i < 5 {', '        print(xs[i])', '        i += 1', '    }', '}');
        const r = await bearhug(['run', 'list.bear'], { 'list.bear': program });
        assert.strictEqual(r.all, text('1', '2', '3', 'panic at list.bear:5: index 3 is outside a list of 3'));
        assert.strictEqual(r.out, text('1', '2', '3'));
        assert.strictEqual(r.code, 101);
    });

    await it('a program that needs C code is told so, by `run` and by `test`', async () => {
        const program = pump + text('extern fn checksum(n: int) -> int', '', 'fn main() {', '    if !set_pump(60) { print("the pump may not run") }', '}', '', 'test "the sum" {', '    assert checksum(2) == 4', '}');
        const run = await bearhug(['run', 'pump.bear'], { 'pump.bear': program });
        assert.deepStrictEqual([run.all, run.code, run.note], [text('pump.bear is not run directly: `lid_closed` is C code'), 4, null]);
        const test = await bearhug(['test', 'pump.bear'], { 'pump.bear': program });
        assert.deepStrictEqual([test.all, test.code, test.note], [text('pump.bear is not run directly: `checksum` is an `extern fn`, which is C code'), 4, null]);
        // and nothing here can build
        const build = await bearhug(['build', 'pump.bear'], { 'pump.bear': program });
        assert.match(build.err, /^`bearhug build` gives the program to a C compiler, and as WebAssembly `bearhug` can't start one/);
        assert.strictEqual(build.code, 1);
    });

    await it('a loop that never ends is ended from outside, with what it printed', async () => {
        const program = text('fn main() {', '    print("going round")', '    var n = 0', '    while true { n += 1 }', '}');
        const r = await bearhug(['run', 'round.bear'], { 'round.bear': program }, { seconds: 1 });
        assert.deepStrictEqual([r.all, r.code, r.stopped], [text('going round'), null, 'time']);
        assert.match(r.note, /^stopped after 1 seconds without an end/);
    });

    await it('so is an `every` that is never left, which takes no time to wait here', async () => {
        const program = text('fn main() {', '    var n = 0', '    every 10ms { n += 1 }', '}');
        const r = await bearhug(['run', 'round.bear'], { 'round.bear': program }, { seconds: 1 });
        assert.deepStrictEqual([r.all, r.code, r.stopped], ['', null, 'time']);
    });

    await it('the stop button ends a run', async () => {
        const program = text('fn main() {', '    while true {}', '}');
        const before = Date.now();
        const r = await bearhug(['run', 'round.bear'], { 'round.bear': program }, { stopAfter: 300 });
        assert.deepStrictEqual([r.code, r.stopped, r.note], [null, 'button', 'stopped']);
        assert.ok(Date.now() - before < 3000);
    });

    await it('a program that prints without end is ended when the page has enough', async () => {
        const program = text('fn main() {', '    var n = 0', '    while true {', '        print("line {n}")', '        n += 1', '    }', '}');
        const r = await bearhug(['run', 'lines.bear'], { 'lines.bear': program }, { most: 20000 });
        assert.deepStrictEqual([r.code, r.stopped, r.note], [null, 'output', 'stopped: it printed more than this page keeps']);
        assert.ok(r.out.startsWith(text('line 0', 'line 1', 'line 2')));
        assert.ok(r.out.length > 20000 && r.out.length < 21000, `${r.out.length} bytes`);
    });

    await it('a program that asks for memory without end is ended at the limit of bearhug.wasm', async () => {
        const program = text('fn main() {', '    print("more and more")', '    var xs = [0]', '    while true { xs.push(1) }', '}');
        const r = await bearhug(['run', 'more.bear'], { 'more.bear': program }, { seconds: 30 });
        // what Rust says about it is left out, and the page says it
        assert.deepStrictEqual([r.code, r.stopped, r.all], [null, 'memory', text('more and more')]);
        assert.match(r.note, /^stopped: it asked for more memory than a program gets on this page/);
    });

    // the stack that bearhug.wasm is built with has room for it, and the usual one has not
    await it('a sum of six hundred numbers in one line', async () => {
        const program = text('fn main() {', `    print(${'1 + '.repeat(599)}1)`, '}');
        const r = await bearhug(['run', 'sum.bear'], { 'sum.bear': program });
        assert.deepStrictEqual([r.all, r.code], [text('600'), 0]);
    });

    await it('time is made up: an hour of sleep is over at once, and `now()` has counted it', async () => {
        const program = text(
            'fn main() {',
            '    let start = now()',
            '    sleep(1h)',
            '    var rounds = 0',
            '    every 10ms {',
            '        rounds += 1',
            '        if now() - start >= 1h + 1s { break }',
            '    }',
            '    let took = now() - start',
            '    print("{rounds} rounds, and {took >= 1h + 1s && took < 1h + 1.1s}")',
            '}',
        );
        const before = Date.now();
        const r = await bearhug(['run', 'hour.bear'], { 'hour.bear': program });
        assert.deepStrictEqual([r.all, r.code], [text('101 rounds, and true'), 0]);
        assert.ok(Date.now() - before < 3000);
    });

    await it('a function that never stops calling itself gets the panic, and the next test still runs', async () => {
        const program = text('fn down(n: int) -> int {', '    down(n + 1) + 1', '}', '', 'test "down" {', '    assert down(1) > 0', '}', '', 'test "after it" {', '    assert 1 + 1 == 2', '}');
        const r = await bearhug(['test', 'down.bear'], { 'down.bear': program });
        assert.strictEqual(r.all, text('  down.bear:2: `down` called itself too deeply, the stack is full', 'FAIL  down', 'ok    after it', '', '1 passed, 1 failed'));
        assert.strictEqual(r.code, 1);
    });

    await it("a value nested deeper than the browser's stack ends with a line that says so", async () => {
        const program = text(
            'struct Link { next: [Link], n: int }',
            '',
            'fn chain(n: int) -> Link {',
            '    var l = Link { next: [], n: 0 }',
            '    for i in 0..n { l = Link { next: [l], n: i } }',
            '    l',
            '}',
            '',
            'fn main() {',
            '    print(chain(200000) == chain(200000))',
            '}',
        );
        const r = await bearhug(['run', 'chain.bear'], { 'chain.bear': program });
        assert.deepStrictEqual([r.all, r.code, r.stopped], ['', null, 'stack']);
        assert.match(r.note, /^stopped: the browser's stack is full/);
    });

    await it('letters that are not ASCII, in a text, a comment and the name of the file', async () => {
        const program = text('// größer als 3 µm, 角度', 'fn main() {', '    let name = "Zoë, 日本語, 🤖"', '    print("{name}: {name.len} bytes")', '    print(4.5um)', '}');
        const r = await bearhug(['run', 'größe.bear'], { 'größe.bear': program });
        assert.deepStrictEqual([r.all, r.code], [text('Zoë, 日本語, 🤖: 21 bytes', '4.5e-06 m'), 0]);
        // a mistake behind such letters points at the right column
        const wrong = text('fn main() {', '    let name = "日本語"; let n: int = "🤖"', '}');
        const bad = await bearhug(['check', 'größe.bear'], { 'größe.bear': wrong });
        assert.strictEqual(bad.code, 1);
        assert.match(bad.err, / --> größe\.bear:2:/);
    });

    await it('an empty program', async () => {
        const check = await bearhug(['check', 'empty.bear'], { 'empty.bear': '' });
        assert.deepStrictEqual([check.all, check.code, check.note], ['no mistakes\n', 0, null]);
        const run = await bearhug(['run', 'empty.bear'], { 'empty.bear': '' });
        assert.deepStrictEqual([run.all, run.code, run.note], [text('empty.bear has no `fn main()`'), 1, null]);
        const test = await bearhug(['test', 'empty.bear'], { 'empty.bear': '' });
        assert.deepStrictEqual([test.all, test.code, test.note], [text('empty.bear has no tests'), 0, null]);
    });

    await it('a program that ends without a word gets one from the page', async () => {
        const r = await bearhug(['run', 'quiet.bear'], { 'quiet.bear': text('fn main() {', '    let n = 1 + 1', '}') });
        assert.deepStrictEqual([r.all, r.code, r.note], ['', 0, 'it came to its end and printed nothing']);
    });

    await it('a program of four thousand lines, with a test for each function', async () => {
        const lines = [];
        for (let i = 0; i < 1000; i++) lines.push(`fn add${i}(x: int) -> int {`, `    x + ${i}`, '}', `test "add${i}" { assert add${i}(1) == ${i + 1} }`);
        lines.push('fn main() {', '    var sum = 0', ...Array.from({ length: 1000 }, (_, i) => `    sum += add${i}(0)`), '    print(sum)', '}');
        const files = { 'long.bear': text(...lines) };
        const run = await bearhug(['run', 'long.bear'], files);
        assert.deepStrictEqual([run.all, run.code], [text('499500'), 0]);
        const test = await bearhug(['test', 'long.bear'], files);
        assert.ok(test.out.endsWith(text('ok    add999', '', '1000 passed, 0 failed')), test.all.slice(-200));
        // a mistake on its last line is found there
        const bad = await bearhug(['check', 'long.bear'], { 'long.bear': files['long.bear'] + 'fn last() -> int { 1m }\n' });
        assert.match(bad.err, / --> long\.bear:5005:/);
    });

    await it('a file that another one uses', async () => {
        const files = { 'main.bear': text('use hw', 'fn main() {', '    print(reach() + 1cm)', '}'), 'hw.bear': text('fn reach() -> cm { 40cm }') };
        const r = await bearhug(['run', 'main.bear'], files);
        assert.deepStrictEqual([r.all, r.code], [text('0.41000000000000003 m'), 0]);
        const missing = await bearhug(['run', 'main.bear'], { 'main.bear': files['main.bear'] });
        assert.deepStrictEqual([missing.all, missing.code], [text("can't read hw.bear: No such file or directory (os error 44)"), 1]);
    });

    await it('a program on stdin, for `bearhug fmt -`', async () => {
        const r = await bearhug(['fmt', '-'], {}, { stdin: 'fn main(){\nprint( 1+1 )\n}\n' });
        assert.deepStrictEqual([r.out, r.code], [text('fn main() {', '    print(1 + 1)', '}'), 0]);
    });

    await it('the fix button: a program with a typo goes in, and comes out right', async () => {
        const typo = example('typo.bear');
        const r = await bearhug(['fix', '-'], {}, { stdin: typo });
        assert.deepStrictEqual([r.out, r.code], [typo.replace('speed == 0m/s', 'speed = 0m/s'), 0]);
        assert.match(r.err, /^line \d+: Write one `=`/);
    });

    await it('the chart of every test, as a picture', async () => {
        const file = { 'pump.bear': example('pump.bear') };
        const r = await bearhug(['draw', '--svg', '--narrow', 'pump.bear'], file);
        assert.deepStrictEqual([r.err, r.code], ['', 0]);
        assert.match(r.out, /^<svg [^>]*viewBox="0 0 600 [\d.]+"[^]*<\/svg>\n$/);
        // the page lets only these in
        assert.deepStrictEqual([...new Set(r.out.match(/<\w+/g))].sort(), ['<circle', '<g', '<path', '<rect', '<svg', '<text']);
        assert.doesNotMatch(r.out, / (on\w+|href|style)=/);
    });

    await it('nothing is written: the files are only read', async () => {
        const r = await bearhug(['fmt', 'messy.bear'], { 'messy.bear': 'fn main(){\nprint( 1+1 )\n}\n' });
        assert.match(r.err, /^can't write messy\.bear: /);
        assert.strictEqual(r.code, 2);
    });

    await it('a program reads a file of the page, writes none, and has no network', async () => {
        const program = text(
            'fn say(r: str ! str) {',
            '    match r {',
            '        ok(t) => print(t)',
            '        err(e) => print(e)',
            '    }',
            '}',
            'fn main() {',
            '    say(read_file("limits.txt"))',
            '    match write_file("log.txt", "x") {',
            '        ok(_) => print("written")',
            '        err(e) => print(e)',
            '    }',
            '    match udp_open(0) {',
            '        ok(s) => print("open")',
            '        err(e) => print(e)',
            '    }',
            '    match tcp_connect("robot.local:502", 100ms) {',
            '        ok(c) => print("connected")',
            '        err(e) => print(e)',
            '    }',
            '}',
            'test "with stand-ins" {',
            '    given file("limits.txt") = "max 7"',
            '    given tcp("10.0.0.2:9") = fn(sent) { [u8(sent.len)] }',
            '    assert (read_file("limits.txt") else "") == "max 7"',
            '    let c = tcp_connect("10.0.0.2:9", 1s) else panic("no connection")',
            '    c.send("abc") else panic("no send")',
            '    assert (c.receive(4, 1s) else []) == [3]',
            '}',
        );
        const files = { 'net.bear': program, 'limits.txt': 'max 40' };
        const r = await bearhug(['run', 'net.bear'], files);
        assert.deepStrictEqual([r.all, r.code], [text('max 40', "can't write log.txt: not allowed", "can't open port 0: no network here", "can't connect to robot.local:502: no network here"), 0]);
        const t = await bearhug(['test', 'net.bear'], files);
        assert.deepStrictEqual([t.out, t.code], [text('ok    with stand-ins', '', '1 passed, 0 failed'), 0]);
    });

    await it('the guide is in there, and `bearhug emit` prints C code', async () => {
        const guide = await bearhug(['guide'], {});
        assert.deepStrictEqual([guide.out, guide.code], [readFileSync(new URL('../docs/guide.md', import.meta.url), 'utf8'), 0]);
        const c = await bearhug(['emit', 'one.bear'], { 'one.bear': text('fn main() {', '    print(1)', '}') });
        assert.ok(c.code === 0 && c.out.includes('#include <stdio.h>') && c.out.includes('int main('), c.all.slice(0, 300));
    });

    // ---- the cases of the language ----

    // tests/cases.rs says what the endings mean. Here a case runs the direct
    // way only, and one that needs C code is told so and left out.
    await it('every case in tests/cases, through bearhug.wasm', async () => {
        const dir = new URL('../tests/cases/', import.meta.url);
        const cases = [];
        for (const file of readdirSync(dir).filter((f) => f.endsWith('.txt')).sort()) {
            for (const part of readFileSync(new URL(file, dir), 'utf8').split('=== ').slice(1)) {
                const [name, rest] = cut(part, '\n');
                const [code, end] = cut(rest, '--- ');
                const [kind, want] = cut(end, '\n');
                cases.push({ name: `${file.slice(0, -4)}: ${name}`, code, kind: kind.trim(), want: want.trimEnd() });
            }
        }
        const wrong = [];
        const ways = { 'as the case says': 0, 'need C code': 0, 'need a disk or a network': 0, 'end at another depth': 0 };
        // as on a chip: tests/cases.rs has the same three as NOT_BARE
        const outside = ['io: files:', 'io: net:', 'io: serial:'];
        const one = async (c) => {
            const [kind, arg] = cut(c.kind, ' ');
            const files = { 'case.bear': c.code };
            if (kind === 'error') {
                const [code, said] = cut(arg, ' ');
                const r = await bearhug(['check', 'case.bear'], files);
                if (r.code === 1 && r.err.includes(`error[${code}]`) && r.err.includes(said)) ways['as the case says']++;
                else wrong.push([c, r]);
                return;
            }
            const r = await bearhug([kind === 'tests' || kind === 'fails' ? 'test' : 'run', 'case.bear'], files, { seconds: 60, most: 1 << 24 });
            const [out, err] = [r.out.trimEnd(), r.err.trimEnd()];
            const good = {
                out: r.code === 0 && out === c.want,
                tests: r.code === 0 && (c.want === '' || out === c.want),
                fails: r.code === 1 && err.includes(arg),
                exit: r.code === 1 && err.includes(arg),
                panic: r.code === 101 && err.includes(arg) && (c.want === '' || out === c.want),
            }[kind];
            // A browser has less stack and less memory than a computer, so a
            // case that fills one of them, or nearly does, ends somewhere else.
            const filled = r.stopped === 'stack' || r.stopped === 'memory' || err.includes('the stack is full');
            const fills = c.kind.includes('the stack is full') && (r.code === 0 || r.code === 101);
            if (r.code === 4 && err.includes(' is not run directly: ')) ways['need C code']++;
            else if (good) ways['as the case says']++;
            else if (outside.some((o) => c.name.startsWith(o))) ways['need a disk or a network']++;
            else if (filled || fills) ways['end at another depth']++;
            else wrong.push([c, r]);
        };
        let next = 0;
        const worker = async () => {
            while (next < cases.length) await one(cases[next++]);
        };
        await Promise.all(Array.from({ length: Math.min(6, availableParallelism()) }, worker));
        const said = wrong.map(([c, r]) => `--- ${c.name}\nwanted ${c.kind}\n${c.want}\ngot ${r.code} ${r.stopped || ''}\n${r.out}${r.err}`);
        assert.ok(wrong.length === 0, `${said.join('\n')}\n${wrong.length} of ${cases.length} cases`);
        // nearly all of them have to be cases that ran
        assert.ok(ways['as the case says'] > cases.length * 0.8, JSON.stringify(ways));
        console.log(`tests/cases: ${Object.entries(ways).map(([way, n]) => `${n} ${way}`).join(', ')}`);
    });

    if (failed.length) {
        console.error(`${failed.length} of ${tried.length + failed.length} did not go as expected`);
        process.exit(1);
    }
    console.log('bearhug.wasm does what the page needs');
}
