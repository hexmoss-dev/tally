# Installing

## Packages

Fedora 44, 45, and Rawhide, from the Copr project [sachesi/meridian](https://copr.fedorainfracloud.org/coprs/sachesi/meridian/):

    sudo dnf copr enable sachesi/meridian
    sudo dnf install tally

openSUSE Tumbleweed and Slowroll, from the OBS project [home:sachesi:meridian](https://build.opensuse.org/project/show/home:sachesi:meridian) (replace `openSUSE_Tumbleweed` with `openSUSE_Slowroll` for Slowroll, or `openSUSE_Factory_ARM` on aarch64):

    sudo zypper addrepo https://download.opensuse.org/repositories/home:/sachesi:/meridian/openSUSE_Tumbleweed/home:sachesi:meridian.repo
    sudo zypper refresh
    sudo zypper install tally

Arch Linux, from the AUR package [meridian-tally](https://aur.archlinux.org/packages/meridian-tally):

    git clone https://aur.archlinux.org/meridian-tally.git
    cd meridian-tally
    makepkg -si

Vendored source archives and checksums are attached to each [release](https://github.com/hexmoss-dev/tally/releases).

## What you need

To build: Rust 1.92 or newer, `just`, `gcc`, `pkg-config`, and the development packages of fontconfig, wayland-client, and xkbcommon. On Fedora that is `gcc fontconfig-devel wayland-devel libxkbcommon-devel just`. `just check` also needs `desktop-file-utils` (`desktop-file-validate`) and `appstream` (`appstreamcli`).

To run: a Wayland compositor and the Vulkan loader (`libvulkan.so.1`).

## Build

    just build          # release
    just build-debug
    just check          # rustfmt, clippy, desktop and metainfo validation
    just test           # unit, UI, and catalog parity tests
    just deny           # advisories, licenses, and sources of dependencies
    just run            # debug build, uninstalled, with tree icons and translations

English strings are compiled into the binary; other languages are loaded at runtime from `locale/<lang>/tally.ftl` under `XDG_DATA_HOME` and `XDG_DATA_DIRS`.

## Install

    sudo just install
    just prefix=$HOME/.local build install
    DESTDIR=/tmp/stage just install

`install` copies what `just build` produced; it never builds. The default prefix is `/usr/local` (overridable via `PREFIX` or `prefix=`). It puts `tally` in `bin`, and the desktop entry, AppStream metainfo, icons, and translations under `share`, then refreshes the desktop and icon caches. With `DESTDIR` set, cache refreshes are skipped for the package manager.

## Remove

    sudo just uninstall
    just prefix=$HOME/.local uninstall

Tally does not store user configuration or state files on disk.
