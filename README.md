# Tally

A desktop calculator written in Rust on `meridian-toolkit`.

## What it does

- Evaluates arithmetic expressions with exact base-10 decimal math, checked overflow, and clean division rounding so decimal fractions such as `0.1 + 0.2` evaluate without binary floating-point drift.
- Supports addition, subtraction, multiplication, division, percentages, nested parentheses, implicit multiplication, unary sign toggling (`+/−`), clear entry (`C`), all clear (`AC`), and backspace.
- Shows a live preview while typing valid expressions and chains subsequent operators directly onto the previous result.
- Keeps a toggleable calculation history sidebar (`F8`) where any past result can be reused with one click and clearing history can be undone from the confirmation toast.
- Supports full desktop keyboard and numpad input, plus `Ctrl+C` and `Ctrl+V` clipboard copy and paste.

> [!NOTE]
> Tally runs natively on Wayland and requires a Vulkan loader (`libvulkan.so.1`).

## Packages

On Fedora, from [Copr](https://copr.fedorainfracloud.org/coprs/sachesi/meridian/):

    sudo dnf copr enable sachesi/meridian
    sudo dnf install tally

Vendored source archives and checksums are attached to each [release](https://github.com/hexmoss-dev/tally/releases).

## Building

    just build
    sudo just install                   # prefix /usr/local
    just prefix=$HOME/.local build install

Building requires Rust 1.92 or newer, `just`, `gcc`, and development packages for `fontconfig`, `wayland-client`, and `xkbcommon`. [docs/installing.md](docs/installing.md) covers dependencies, staging with `DESTDIR`, and removal.

## Documentation

- [Installing](docs/installing.md)
- [Using Tally](docs/usage.md)
- [Contributing](CONTRIBUTING.md)

The interface is available in English, Russian, and Ukrainian.

Tally is free software under the GNU General Public License, version 3 or later; see [LICENSE](LICENSE).
