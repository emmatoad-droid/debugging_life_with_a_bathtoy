# 🦆 Debugging Life with a Bath Toy

```
    __
___( o)>   Quack.
\ <_. )
 `---'
```

**If you're stuck, tell the duck.**

[![License: MIT](https://img.shields.io/badge/license-MIT-yellow.svg)](LICENSE)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-orange.svg)](https://www.rust-lang.org/)

A tiny Rust command-line program. Run it, and a duck gives you a quack and a small, slightly philosophical piece of life advice. He won't interrupt. He can't. He's a duck.

---

## What is rubber duck debugging?

Rubber duck debugging is a programming technique: when you're stuck, you explain the problem, out loud, to a rubber duck.

It works because explaining forces you to:

- slow down
- put the problem into words
- say what you *expected* to happen, and what *actually* happened
- notice the gap between the two

The answer is usually hiding in the explaining.

This project is the duck, in your terminal.

## Features

- 🦆 A quack, every time
- 🧠 Ten pieces of duck wisdom, picked at random
- 📦 Zero external dependencies, only the Rust standard library
- ⚡ Compiles in seconds and runs instantly

## Example output

```console
$ cargo run

    __
___( o)>   ...quack.
\ <_. )
 `---'

🦆 Drink some water. Then try again.
```

```console
$ cargo run

    __
___( o)>   Quack.
\ <_. )
 `---'

🦆 Texts you shouldn't send? Don't send them. Tell me instead.
```

## Getting started

You'll need [Rust and Cargo](https://www.rust-lang.org/tools/install) installed.

### Clone it

```bash
git clone https://github.com/emmatoad-droid/debugging_life_with_a_bathtoy.git
cd debugging_life_with_a_bathtoy
```

### Run it

```bash
cargo run
```

Run it again for a different quack and a different bit of wisdom.

### Install it (optional)

To get the duck as a command you can run from anywhere:

```bash
cargo install --path .
debugging-life-with-a-bathtoy
```

## Example wisdom

> You don't have to solve it today. Explain it to someone first. Preferably me.

> It's probably a semicolon. It's always a semicolon.

> The borrow checker isn't against you, love. It's just very worried about you.

> Nobody knows what they're doing. Some of us just have a duck.

There are ten in total. Run the duck to find the rest.

## How it works

The whole program lives in `src/main.rs`:

- **Quotes and quacks** are two constant arrays of string slices.
- **Randomness** comes from the current time in nanoseconds since the Unix epoch, run through a small bit-mixing function. That keeps the picks feeling random without pulling in the `rand` crate. It's good enough for a duck, but not suitable for anything that needs real randomness.
- **The duck** is a raw string literal, printed with the quack beside him.

No dependencies means no `Cargo.lock` surprises and no waiting for downloads.

## Adding your own wisdom

1. Open `src/main.rs`.
2. Add a line to the `WISDOM` array.
3. Change the array length in its type, for example `[&str; 10]` becomes `[&str; 11]`.
4. `cargo run`

Pull requests with good duck advice are very welcome. 🐥

## Licence

Released under the [MIT Licence](LICENSE). Do what you like with the duck.

## About

Made by [Emma](https://github.com/emmatoad-droid) for **Chaos Gremlin Press**, as the digital companion to the zine *If Ya Stuck Tell the Duck!*

Quack. 🦆
