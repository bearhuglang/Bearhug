# What the mistakes mean

Every mistake has a number. `bearhug explain D020` prints its part of this page.
A block that is marked *wrong* gives that mistake, and one that is marked
*right* builds. The tests try all of them after every change.

## D001: A sign that doesn't belong here

Bearhug doesn't know this sign, or not in this place. A comment starts with `//` and not with `#`.

*Wrong:*

```
# the arm
fn main() {}
```

*Right:*

```
// the arm
fn main() {}
```

## D002: A text that isn't closed

A text needs a quotation mark at both ends, on one line. Inside it, `{x}` puts a value in, so a lone `{` has to be written `{{`.

*Wrong:*

```
fn main() { print("abc) }
```

*Right:*

```
fn main() { print("abc") }
```

## D003: Something else was expected

The compiler was reading one thing and found another. Look at the place the arrow points to, and right before it. There are no classes, for example: use a `struct`.

*Wrong:*

```
class Arm {
}
fn main() {}
```

*Right:*

```
struct Arm { angle: deg }
fn main() {}
```

## D004: A name that can't be used

Types start with a capital letter, everything else with a small one. The name of a unit, such as `V` or `m`, is taken.

*Wrong:*

```
type V = -1m/s..=1m/s
fn main() {}
```

*Right:*

```
type Speed = -1m/s..=1m/s
fn main() {}
```

## D005: The same name twice

Two things have one name, or the name is built in.

*Wrong:*

```
unit m = 5cm
fn main() {}
```

*Right:*

```
unit span = 5cm
fn main() {}
```

## D006: A unit that doesn't exist

The number has a unit nobody has declared. `bearhug guide` lists the ones that are built in, and `unit inch = 2.54cm` makes a new one.

*Wrong:*

```
fn main() { print(3inch) }
```

*Right:*

```
unit inch = 2.54cm
fn main() { print(3inch) }
```

## D007: There's nothing called that

The name isn't known here. It may be a typing mistake, or it's declared inside another block or another file. `sleep` waits, for example, and `delay` doesn't exist.

*Wrong:*

```
fn main() {
    delay(100ms)
}
```

*Right:*

```
fn main() {
    sleep(100ms)
}
```

## D008: It has to be known before the program runs

A constant, or the end of a range, is worked out while the program is built. So it can use numbers and other constants, and nothing that happens later.

*Wrong:*

```
const START = now()
fn main() {}
```

*Right:*

```
fn main() {
    let start = now()
    print(start)
}
```

## D009: Numbers that can't work

The range is empty, the period is zero, a pause is less than nothing, or something
is divided by zero.

*Wrong:*

```
type Level = 10..=1
fn main() {}
```

*Right:*

```
type Level = 1..=10
fn main() {}
```

## D010: The wrong type

A function, a variable or an operator wants one type and got another. Nothing converts by itself: `float(n)` and `int(x)` do it.

*Wrong:*

```
fn half(x: float) -> float { x / 2.0 }
fn main() {
    let n = 3
    print(half(n))
}
```

*Right:*

```
fn half(x: float) -> float { x / 2.0 }
fn main() {
    let n = 3
    print(half(float(n)))
}
```

## D011: Units that don't go together

You can add metres to centimetres, and not metres to seconds. A number with no unit fits nowhere a unit is expected.

*Wrong:*

```
fn main() { print(2m + 4s) }
```

*Right:*

```
fn main() { print(2m + 40cm) }
```

## D012: Too many or too few types in the brackets

A type such as `Pair<A, B>` needs exactly as many types as it was declared with.

*Wrong:*

```
struct Pair<A, B> { a: A, b: B }
fn f(p: Pair<int>) {}
fn main() {}
```

*Right:*

```
struct Pair<A, B> { a: A, b: B }
fn f(p: Pair<int, m>) {}
fn main() {}
```

## D013: A type that contains itself

A value of this type would hold another one, which holds another one, and so on. A list can be empty, so it ends.

*Wrong:*

```
struct Part { next: Part? }
fn main() {}
```

*Right:*

```
struct Part { next: [Part] }
fn main() {}
```

## D014: Something that gives no value

A value is needed here, and this gives none. A function gives back its last line, so the last line can't be a `let`.

*Wrong:*

```
fn two() -> int { let x = 2 }
fn main() {}
```

*Right:*

```
fn two() -> int { 2 }
fn main() {}
```

## D015: `break` outside a loop

`break` and `continue` only mean something inside `for`, `while` and `every`.

*Wrong:*

```
fn main() { break }
```

*Right:*

```
fn main() {
    for i in 0..3 { if i == 1 { break } }
}
```

## D016: A type that can't be worked out

An empty list or a `none` could be anything. Say what it is.

*Wrong:*

```
fn main() { let xs = [] }
```

*Right:*

```
fn main() { let xs: [int] = [] }
```

## D017: It doesn't have that

This type has no field or function with that name. When there is a close one, the message names it.

*Wrong:*

```
struct Arm { angle: deg }
fn main() {
    let a = Arm { angle: 3deg }
    print(a.angel)
}
```

*Right:*

```
struct Arm { angle: deg }
fn main() {
    let a = Arm { angle: 3deg }
    print(a.angle)
}
```

## D018: The wrong number of values

The function takes more values, or fewer.

*Wrong:*

```
fn add(a: int, b: int) -> int { a + b }
fn main() { print(add(1)) }
```

*Right:*

```
fn add(a: int, b: int) -> int { a + b }
fn main() { print(add(1, 2)) }
```

## D019: It isn't a function

Only a function can be called with `( )`.

*Wrong:*

```
fn main() {
    let n = 3
    print(n(2))
}
```

*Right:*

```
fn main() {
    let n = 3
    print(n * 2)
}
```

## D020: Outside the limits

The number is known already, and it's outside the range of its type. Either the number is wrong, or the machine can do more than the type says. Change the type only if the machine really can.

*Wrong:*

```
type Elbow = -90deg..=90deg
fn turn(a: Elbow) {}
fn main() { turn(400deg) }
```

*Right:*

```
type Elbow = -90deg..=90deg
fn turn(a: Elbow) {}
fn main() { turn(40deg) }
```

## D021: It could be outside the limits

This value is only known when the program runs, so it could be anything. `clamp` takes the nearest value inside. `check` gives `none` when it is outside, and then you say what happens.

*Wrong:*

```
type Elbow = -90deg..=90deg
fn turn(a: Elbow) {}
fn go(asked: deg) { turn(asked) }
fn main() {}
```

*Right:*

```
type Elbow = -90deg..=90deg
fn turn(a: Elbow) {}
fn go(asked: deg) { turn(Elbow.clamp(asked)) }
fn main() {}
```

## D022: The number doesn't fit

Small whole numbers hold little: `u8` goes from 0 to 255. Use a larger type.

*Wrong:*

```
fn main() { let x: u8 = 256 }
```

*Right:*

```
fn main() { let x: u16 = 256 }
```

## D023: Past the end of an array

The first item is number 0, so the last one of three is number 2.

*Wrong:*

```
fn main() {
    let a: [int; 3] = [1, 2, 3]
    print(a[3])
}
```

*Right:*

```
fn main() {
    let a: [int; 3] = [1, 2, 3]
    print(a[2])
}
```

## D030: What must never happen can happen

Bearhug tried every order of events and found one that breaks a `never`. The message lists the steps that lead there. Usually an action is missing its `when`.

*Wrong:*

```
machine Airlock {
    inner: bool = false
    outer: bool = false
    on open_inner when !outer { inner = true }
    on open_outer { outer = true }
    never inner && outer
}
fn main() {}
```

*Right:*

```
machine Airlock {
    inner: bool = false
    outer: bool = false
    on open_inner when !outer { inner = true }
    on open_outer when !inner { outer = true }
    never inner && outer
}
fn main() {}
```

## D031: No plan for running late

A `within` says how long something may take. It also has to say what happens when the time is up, or the robot would just stand there.

*Wrong:*

```
fn main() {
    within 2s { sleep(1s) }
}
```

*Right:*

```
fn main() {
    within 2s { sleep(1s) } else { print("too late") }
}
```

## D032: A time limit that can't work

The function can go on forever without ever looking at the clock, so a `within` around it couldn't stop it.

*Wrong:*

```
fn f(n: int) { f(n) }
fn main() {
    within 1s { f(1) } else {}
}
```

## D033: Only its own actions change a machine

The rules of a `machine` hold because nothing else can touch its fields. Start it with `Door()` and call its actions.

*Wrong:*

```
machine Door {
    open: bool = false
    on push { open = true }
}
fn main() { let d = Door { open: true } }
```

*Right:*

```
machine Door {
    open: bool = false
    on push { open = true }
}
fn main() {
    var d = Door()
    d.push()
}
```

## D034: A case is missing

A `match` has to say what happens for every value there can be.

*Wrong:*

```
enum Leg { Left, Right }
fn side(l: Leg) -> int { match l { Leg.Left => 1 } }
fn main() {}
```

*Right:*

```
enum Leg { Left, Right }
fn side(l: Leg) -> int {
    match l {
        Leg.Left => 1
        Leg.Right => 2
    }
}
fn main() {}
```

## D035: A case that can't happen

The cases above it already cover everything, so this one is never reached.

*Wrong:*

```
fn f(x: bool) -> int { match x { true => 1, false => 2, _ => 3 } }
fn main() {}
```

*Right:*

```
fn f(x: bool) -> int { match x { true => 1, false => 2 } }
fn main() {}
```

## D036: A constant in a pattern

In a `match`, a name stands for whatever comes. The name of a constant would look like a comparison and not be one, so it's refused.

*Wrong:*

```
const limit = 3
fn f(x: int) -> int { match x { limit => 1, _ => 2 } }
fn main() {}
```

*Right:*

```
const limit = 3
fn f(x: int) -> int { if x == limit { 1 } else { 2 } }
fn main() {}
```

## D037: Too many states to try

To check a machine, Bearhug tries everything it can be. A plain `int` could be anything, so give the field a range.

*Wrong:*

```
machine Counter {
    n: int = 0
    on up { n += 1 }
}
fn main() {}
```

*Right:*

```
type Few = 0..=9
machine Counter {
    n: Few = 0
    on up when n < 9 { n = Few.clamp(n + 1) }
}
fn main() {}
```

## D038: It can't be checked inside a machine

A machine sticks to what Bearhug can try out completely: `bool`, enums and whole numbers with a range. Texts, floats, loops and calls stay outside.

*Wrong:*

```
machine Door {
    open: bool = false
    on push { open = "a" == "b" }
}
fn main() {}
```

*Right:*

```
machine Door {
    open: bool = false
    on push { open = true }
}
fn main() {}
```

## D040: It was given away already

A list or a text has one owner. After `let b = a` it belongs to `b`. Make a `.copy()` if you need both.

*Wrong:*

```
fn main() {
    let a = [1]
    let b = a
    print(a)
}
```

*Right:*

```
fn main() {
    let a = [1]
    let b = a.copy()
    print(a)
}
```

## D041: It can't be given away here

The value is only lent to this function, or it's a part of something else. Say `own` to take it over.

*Wrong:*

```
fn keep(xs: [int]) -> [int] { xs }
fn main() {}
```

*Right:*

```
fn keep(own xs: [int]) -> [int] { xs }
fn main() {}
```

## D042: Something is using it right now

A value can't change while something else reads it. A loop over a list can't make the list longer, for example.

*Wrong:*

```
fn main() {
    var xs = [1, 2]
    for x in xs { xs.push(x) }
}
```

*Right:*

```
fn main() {
    var xs = [1, 2]
    for x in xs.copy() { xs.push(x) }
}
```

## D043: It can't change

`let` makes a value that stays as it is. `var` makes one that can change.

*Wrong:*

```
fn main() {
    let n = 1
    n = 2
}
```

*Right:*

```
fn main() {
    var n = 1
    n = 2
    print(n)
}
```

## D044: This code never runs

Everything after a `return`, a `break` or a loop with no end is skipped.

*Wrong:*

```
fn f() -> int {
    return 1
    print("x")
}
fn main() {}
```

*Right:*

```
fn f() -> int {
    print("x")
    return 1
}
fn main() {}
```

## D045: An error that nobody looks at

This can go wrong, and the program would go on as if it had not. Give a value for that case, or pass the error on with `?`.

*Wrong:*

```
fn main() { read_file("a.txt") }
```

*Right:*

```
fn main() {
    let text = read_file("a.txt") else ""
    print(text)
}
```

## D046: `?` has nowhere to go

`?` hands an error, or a `none`, to whoever called this function. So the function has to be able to give one back.

*Wrong:*

```
fn first() -> int? { 1 }
fn main() { let x = first()? }
```

*Right:*

```
fn first() -> int? { 1 }
fn main() {
    let x = first() else 0
    print(x)
}
```

## D047: A line that does nothing

This line works out a value, and nobody gets it. Mostly something else was meant: `speed == 0m/s` compares, and leaves `speed` as it is.

*Wrong:*

```
type Speed = -1m/s..=1m/s
motor fn drive(v: Speed)
    when true
    off 0m/s
fn main() {
    var speed: Speed = 0.5m/s
    drive(speed)
    speed == 0m/s
    drive(speed)
}
```

*Right:*

```
type Speed = -1m/s..=1m/s
motor fn drive(v: Speed)
    when true
    off 0m/s
fn main() {
    var speed: Speed = 0.5m/s
    drive(speed)
    speed = 0m/s
    drive(speed)
}
```

## D048: A question with one answer

A value has limits, and the number next to it is outside them, so the answer is known before the robot moves. Mostly the limit is what's wrong, or the number: a stop that waits for `v > 5m/s` never comes when `v` can't go above 1 m/s.

*Wrong:*

```
type Speed = -1m/s..=1m/s
fn too_fast(v: Speed) -> bool { v > 5m/s }
fn main() {
    print(too_fast(0.5m/s))
}
```

*Right:*

```
type Speed = -1m/s..=1m/s
fn too_fast(v: Speed) -> bool { v > 0.8m/s }
fn main() {
    print(too_fast(0.5m/s))
}
```

## D050: Too many copies of one function

A function that is written once for many types is built again for each type it is used with. This program would need more than there is room for, which is mostly a function that calls itself with a new type every time.

## D052: Memory that is thrown away with the arena

Everything made inside an `arena` is gone when it ends. A number can leave it. A text or a list can't.

*Wrong:*

```
fn main() {
    let s = arena { "a{1}" }
    print(s)
}
```

*Right:*

```
fn main() {
    let n = arena { "a{1}".len }
    print(n)
}
```

## D053: Two threads could touch the same thing

A `parallel for` runs on every core at once. It can't print, use motors or sensors, or change something the other rounds can see.

*Wrong:*

```
fn main() {
    var sum = 0
    let xs = [1, 2]
    parallel for x in xs { sum += x }
}
```

*Right:*

```
fn main() {
    var sum = 0
    let xs = [1, 2]
    for x in xs { sum += x }
    print(sum)
}
```

## D054: C can't take this

Only numbers, measurements, `bool`, points and a few more go to C and back. A list goes as an array with a fixed length.

*Wrong:*

```
extern fn show(xs: [str])
fn main() {}
```

*Right:*

```
extern fn show(n: int)
fn main() {}
```

## D055: How far may the motor go?

A motor takes one number, and its type has to have limits. That range is as far as the motor will ever go.

*Wrong:*

```
motor fn drive(v: m/s)
    when true
    off 0m/s
fn main() {}
```

*Right:*

```
type Speed = -1m/s..=1m/s
motor fn drive(v: Speed)
    when true
    off 0m/s
fn main() {}
```

## D056: When may the motor run?

Every motor needs a rule. If it may really always run, say so with `when true`.

*Wrong:*

```
type Power = 0..=100
motor fn pump(p: Power)
    off 0
fn main() {}
```

*Right:*

```
type Power = 0..=100
motor fn pump(p: Power)
    when true
    off 0
fn main() {}
```

## D057: What does the motor get at the end?

When the program ends, crashes or gets stuck, the motor is sent its `off` value. Without one it would keep going.

*Wrong:*

```
type Power = 0..=100
motor fn pump(p: Power)
    when true
fn main() {}
```

*Right:*

```
type Power = 0..=100
motor fn pump(p: Power)
    when true
    off 0
fn main() {}
```

## D058: How long is a reading good for?

A sensor that can miss a reading (`T?`) has to say when the last one is too old. A sensor that always answers has no use for `fresh`.

*Wrong:*

```
sensor fn height() -> m?
fn main() {}
```

*Right:*

```
sensor fn height() -> m? fresh 100ms
fn main() {}
```

## D059: The rule forbids the safe value

The `off` value is sent when things go wrong, so the rule must allow it every time.

*Wrong:*

```
sensor fn stopped() -> bool
motor fn brake(on: bool)
    when on || stopped()
    off false
fn main() {}
```

*Right:*

```
sensor fn stopped() -> bool
motor fn brake(on: bool)
    when on || stopped()
    off true
fn main() {}
```

## D060: The safe value has to be a plain one

The `off` value goes out in the middle of a crash. There's no time to work anything out, so write the number itself.

*Wrong:*

```
type Power = 0..=100
fn low() -> Power { 0 }
motor fn pump(p: Power)
    when true
    off low()
fn main() {}
```

*Right:*

```
type Power = 0..=100
motor fn pump(p: Power)
    when true
    off 0
fn main() {}
```

## D061: Only for tests

`given`, `program_ends()`, `all_sent` and a few more make up a world for a test. A program that runs has a real one.

*Wrong:*

```
fn main() { program_ends() }
```

*Right:*

```
test "the end" { program_ends() }
```

## D062: A point in which frame?

A place means nothing until you say whose axes it is measured on.

*Wrong:*

```
frame Base
fn reach(p: point) {}
fn main() {}
```

*Right:*

```
frame Base
fn reach(p: point in Base) {}
fn main() {}
```

## D063: Points that don't go together

Both sides have to be in the same frame. And a point is a place, so two of them can't be added: add a vector to a point.

*Wrong:*

```
frame Base
fn main() {
    let a = Base.point(1m, 0m, 0m)
    print(a + a)
}
```

*Right:*

```
frame Base
fn main() {
    let a = Base.point(1m, 0m, 0m)
    print(a + Base.vec(1m, 0m, 0m))
}
```

## D064: A recording that doesn't fit the program

The file is missing, or it was made by a program with other settings, motors or sensors.

*Wrong:*

```
test "that run" {
    given recorded("nowhere.rec")
}
```

## D065: It can't change by a rate

`changing by` makes a number grow or shrink while a test runs. A `bool` has no rate. Use `after` for something that switches.

*Wrong:*

```
sensor fn lid() -> bool
test "t" { given lid() = true changing by 1/1s }
```

*Right:*

```
sensor fn lid() -> bool
test "t" { given lid() = true after 1s }
```

## D066: A `steady` loop that could be late

A `steady` loop promises to keep its time. So nothing in it may wait, print, ask for memory or loop without an end, and that counts for every function it calls.

*Wrong:*

```
fn main() {
    every 1ms steady {
        print(1)
    }
}
```

*Right:*

```
fn main() {
    var n = 0
    every 1ms steady {
        n += 1
        if n == 5 { break }
    }
    print(n)
}
```

## D067: A rule that does something

The rule of a motor is looked at every few milliseconds, at any moment. So it may only ask: sensors, `sent(...)` and functions that do no more than that.

*Wrong:*

```
type Power = 0..=100
motor fn pump(p: Power)
    when p == 0 || file_exists("fast")
    off 0
fn main() {}
```

*Right:*

```
type Power = 0..=100
sensor fn fast() -> bool
motor fn pump(p: Power)
    when p == 0 || fast()
    off 0
fn main() {}
```

## D068: The result doesn't fit

The numbers are fine, and what comes out of them is too large for the type.

*Wrong:*

```
fn main() { let a: u8 = 200 + 56 }
```

*Right:*

```
fn main() { let a: u16 = 200 + 56 }
```

## D069: A variable with the name of a unit

`8m/s` is a speed. If `s` is also a variable, nobody can tell which one is meant. Give the variable a longer name.

*Wrong:*

```
fn main() {
    let s = 4s
    print(8m/s)
}
```

*Right:*

```
fn main() {
    let time = 4s
    print(8m / time)
}
```

## D070: It changes while it is being used

The value would be different before and after, in the middle of one line. Do it in two lines.

*Wrong:*

```
machine Lamp {
    on_now: bool = true
    on go {
        let same = {
            var a = 1
            a == {
                a = 5
                1
            }
        }
        on_now = same
    }
}
fn main() {}
```

## D071: One name for a field and a constant

Inside the machine nobody could tell which of the two is meant. Rename one.

*Wrong:*

```
const armed = true
machine Trap {
    armed: bool = false
    fire: bool = armed
    never fire
}
fn main() {}
```

*Right:*

```
const armed_first = false
machine Trap {
    armed: bool = false
    fire: bool = armed_first
    never fire
}
fn main() {}
```

## D072: It can't be the key of a map

A key is a whole number, a text or a `bool`.

*Wrong:*

```
fn main() { var m: [float: int] = [:] }
```

*Right:*

```
fn main() {
    var m: [int: int] = [:]
    m[1] = 2
}
```

## D073: The same key twice

Only one of the two values could be kept.

*Wrong:*

```
fn main() {
    let m = ["a": 1, "b": 2, "a": 3]
    print(m.len)
}
```

*Right:*

```
fn main() {
    let m = ["a": 1, "b": 2, "c": 3]
    print(m.len)
}
```

## D076: It can't be used as a value

Your own functions can be passed around by their name. A sensor, a motor and some built-in ones can't. Put a call to it into a small function.

*Wrong:*

```
sensor fn lid() -> bool
fn main() { let f = lid }
```

*Right:*

```
sensor fn lid() -> bool
fn main() {
    let f = fn() -> bool { lid() }
    print(f())
}
```

## D077: What does this function take?

Nothing around it says which type `x` has, so write it down.

*Wrong:*

```
fn main() { let f = fn(x) { x * 2 } }
```

*Right:*

```
fn main() {
    let f = fn(x: int) -> int { x * 2 }
    print(f(2))
}
```

## D078: A copy that changes for nothing

A function value keeps its own copy of what it uses from outside. Changing the copy changes nothing out there, which is never what was meant. Give a value back instead.

*Wrong:*

```
fn main() {
    var total = 0
    let add = fn(x: int) { total += x }
    add(3)
}
```

*Right:*

```
fn main() {
    var total = 0
    let add = fn(sum: int, x: int) -> int { sum + x }
    total = add(total, 3)
    print(total)
}
```

## D079: Functions can't be compared

Two functions can do the same thing and still be two. Compare what they give back.

*Wrong:*

```
fn main() {
    let a = [fn(x: int) -> int { x }]
    print(a == a)
}
```

*Right:*

```
fn main() {
    let f = fn(x: int) -> int { x }
    print(f(1) == f(1))
}
```

## D080: A machine can't hold a function

Bearhug couldn't try out what the function might do. Work the answer out first and hand that to the action.

*Wrong:*

```
machine Door {
    open: bool = false
    on push(f: fn(int) -> bool) { open = f(1) }
}
fn main() {}
```

*Right:*

```
machine Door {
    open: bool = false
    on push(yes: bool) { open = yes }
}
fn main() {}
```

## D081: The motor can say no

A motor refuses a value its rule forbids, and says `false`. The program has to look at that answer, or it would go on as if the motor ran.

*Wrong:*

```
type Power = 0..=100
sensor fn lid() -> bool
motor fn pump(p: Power)
    when p == 0 || lid()
    off 0
fn main() { pump(60) }
```

*Right:*

```
type Power = 0..=100
sensor fn lid() -> bool
motor fn pump(p: Power)
    when p == 0 || lid()
    off 0
fn main() {
    if !pump(60) { print("the lid is open") }
}
```

## D087: How long may it wait?

A connection can hang forever. Say how long is long enough.

*Wrong:*

```
fn main() ! str {
    let conn = tcp_connect("192.168.1.20:502")?
}
```

*Right:*

```
fn main() ! str {
    let conn = tcp_connect("192.168.1.20:502", 1s)?
    conn.close()
}
```

## D088: It can't be copied

A socket or a port is one real thing, so there can't be a second one. A function value would need a copy of its own.

*Wrong:*

```
fn main() ! str {
    let sock = udp_open(9000)?
    let f = fn(x: int) -> int { x + sock.port }
}
```

*Right:*

```
fn main() ! str {
    let sock = udp_open(9000)?
    let port = sock.port
    let f = fn(x: int) -> int { x + port }
    print(f(1))
}
```

## D089: A microcontroller has none of that

Files, the network and serial ports belong to an operating system, and `bearhug mcu` writes code for a chip without one. Use a sensor or an `extern fn` that you write in C.

## D090: A made-up file that can't be

`given file("name")` takes one path, and the file holds a text or bytes.

*Wrong:*

```
test "t" { given file("a.txt") = 40 }
```

*Right:*

```
test "t" {
    given file("a.txt") = "40"
    assert (read_file("a.txt") else "") == "40"
}
```

## D091: Only opening makes one

A socket or a serial port comes from the function that opens it.

*Wrong:*

```
fn main() { let p = Serial { id: 1 } }
```

*Right:*

```
fn main() ! str {
    let p = serial_open("/dev/ttyUSB0", 115200)?
    p.clear()
}
```

## D092: Serial ports on Windows

A program that opens a serial port doesn't build for Windows yet. It does on Linux and macOS, and its tests run everywhere.

## D093: A speed the port doesn't have

Serial ports have fixed speeds: 9600, 57600, 115200, 1000000 and a few more.

*Wrong:*

```
fn main() ! str {
    let port = serial_open("/dev/ttyUSB0", 115000)?
}
```

*Right:*

```
fn main() ! str {
    let port = serial_open("/dev/ttyUSB0", 115200)?
    port.clear()
}
```

## D094: It can't be a setting

A setting is typed in when the program starts, as one word. So it is a number, a measurement, a `bool` or a text.

*Wrong:*

```
setting way = [1, 2]
fn main() {}
```

*Right:*

```
setting way = 2
fn main() { print(way) }
```

## D095: Which one of the group?

The enum in front says which motor this is, so its name stands for that one case inside the rule and can't be used for something else.

*Wrong:*

```
type Power = 0..=9
enum Joint { Pan, Shoulder }
motor fn turn(j: Joint, p: Power)
    when p == 0 || [1rad].all(fn(j) { j < 2rad })
    off 0
fn main() {}
```

*Right:*

```
type Power = 0..=9
enum Joint { Pan, Shoulder }
motor fn turn(j: Joint, p: Power)
    when p == 0 || [1rad].all(fn(a) { a < 2rad })
    off 0
fn main() {}
```

## D096: It can't come late

`late` is for a sensor with `fresh`: a reading that was already old when it came.

*Wrong:*

```
test "t" { given file("a.txt") = "a" late 1s }
```

*Right:*

```
sensor fn height() -> m? fresh 1s
test "t" { given height() = 1m late 200ms }
```

## D097: A topic that doesn't fit

The `topic` line has a message, or a field of it, that this motor or sensor can't use. Two that share a topic need the same message.

*Wrong:*

```
type Speed = -1m/s..=1m/s
motor fn drive(v: Speed)
    when true
    off 0m/s
    topic "cmd_vel"
fn main() {}
```

*Right:*

```
type Speed = -1m/s..=1m/s
motor fn drive(v: Speed)
    when true
    off 0m/s
    topic "cmd_vel" geometry_msgs/Twist.linear.x
fn main() {}
```

## D099: Too many brackets inside each other

The program is nested deeper than the compiler reads. Move a part of it into a function of its own.
