#!/bin/sh
# Gets the newest bearhug for this computer.
#
#   curl -fsSL https://raw.githubusercontent.com/bearhuglang/Bearhug/main/install.sh | sh
#
# The release goes to ~/.bearhug, with its examples and drivers, and
# ~/.local/bin/bearhug is a link to the program in it. Run it again for a newer
# release: what an older one put in ~/.bearhug is replaced. Nothing is unpacked
# before its SHA-256 is the one that the release says.
#
#   BEARHUG_HOME      another place than ~/.bearhug
#   BEARHUG_BIN       another place than ~/.local/bin for the link
#   BEARHUG_VERSION   a release such as v0.1.0, and not the newest

set -eu

get() {
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$1" -o "$2" && return
    elif command -v wget >/dev/null 2>&1; then
        wget -q "$1" -O "$2" && return
    else
        echo "This needs curl or wget." >&2
        exit 1
    fi
    echo "Could not get $1" >&2
    exit 1
}

# Everything is in a function, so that half a download does nothing.
main() {
    home=${BEARHUG_HOME:-$HOME/.bearhug}
    bin=${BEARHUG_BIN:-$HOME/.local/bin}
    version=${BEARHUG_VERSION:-latest}

    system="$(uname -s) $(uname -m)"
    case $system in
        "Darwin arm64") name=bearhug-macos-arm64 ;;
        "Darwin x86_64") name=bearhug-macos-x86_64 ;;
        "Linux x86_64") name=bearhug-linux-x86_64 ;;
        "Linux aarch64" | "Linux arm64") name=bearhug-linux-arm64 ;;
        *)
            echo "There is no bearhug to download for $system." >&2
            echo "It builds from the source with Rust:" >&2
            echo "  cargo install --git https://github.com/bearhuglang/Bearhug" >&2
            exit 1
            ;;
    esac

    from=https://github.com/bearhuglang/Bearhug/releases
    if [ "$version" = latest ]; then
        from=$from/latest/download
    else
        from=$from/download/$version
    fi

    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    get "$from/$name.tar.gz" "$tmp/$name.tar.gz"
    get "$from/SHA256SUMS" "$tmp/SHA256SUMS"
    right=$(awk -v f="$name.tar.gz" '$2 == f { print $1 }' "$tmp/SHA256SUMS")
    if command -v sha256sum >/dev/null 2>&1; then
        got=$(sha256sum "$tmp/$name.tar.gz")
    else
        got=$(shasum -a 256 "$tmp/$name.tar.gz") # a Mac has this one
    fi
    if [ -z "$right" ] || [ "${got%% *}" != "$right" ]; then
        echo "The download isn't the file that was released, so nothing was installed." >&2
        echo "  released    ${right:-(not in the list)}" >&2
        echo "  downloaded  ${got%% *}" >&2
        exit 1
    fi
    tar xzf "$tmp/$name.tar.gz" -C "$tmp"

    mkdir -p "$home" "$bin"
    for f in "$tmp/$name"/*; do
        rm -rf "${home:?}/$(basename "$f")"
        mv "$f" "$home/"
    done
    ln -sf "$home/bearhug" "$bin/bearhug"

    echo "$("$home/bearhug" -V) is in $home, and $bin/bearhug is a link to it."

    # bearhug turns a program into C, so `bearhug run` needs a C compiler.
    case $system in
        Darwin*)
            if ! xcode-select -p >/dev/null 2>&1; then
                echo
                echo "There is no C compiler here yet. This gets Apple's:"
                echo "  xcode-select --install"
            fi
            ;;
        *)
            if ! command -v "${CC:-cc}" >/dev/null 2>&1; then
                echo
                echo "There is no C compiler here yet. bearhug calls \`cc\`:"
                echo "gcc or clang from your package manager will do."
            fi
            ;;
    esac

    case ":$PATH:" in
        *":$bin:"*)
            found=$(command -v bearhug || true)
            if [ "$found" != "$bin/bearhug" ]; then
                echo
                echo "Another bearhug comes first on your path: $found"
            fi
            ;;
        *)
            echo
            shell=${SHELL:-}
            case ${shell##*/} in
                fish)
                    echo "$bin is not on your path yet. This puts it there:"
                    echo "  fish_add_path $bin"
                    ;;
                zsh | bash)
                    rc=.${shell##*/}rc
                    # a Mac's terminal reads this one for bash
                    case "$system $rc" in Darwin*.bashrc) rc=.bash_profile ;; esac
                    echo "$bin is not on your path yet. Put this line in ~/$rc:"
                    echo "  export PATH=\"$bin:\$PATH\""
                    ;;
                *)
                    echo "$bin is not on your path yet. Your shell has to know:"
                    echo "  export PATH=\"$bin:\$PATH\""
                    ;;
            esac
            ;;
    esac

    echo
    echo "Try it:"
    echo "  bearhug hug $home/examples/dock.bear"
    echo "  bearhug new rover"
}

main
