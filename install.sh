#!/bin/sh
set -eu

main() {
    repo=https://github.com/aodihis/rhs
    folder="$HOME/.local/bin"

    case "$(uname -s) $(uname -m)" in
        "Linux x86_64") target=x86_64-unknown-linux-gnu ;;
        "Linux aarch64") target=aarch64-unknown-linux-gnu ;;
        "Darwin x86_64") target=x86_64-apple-darwin ;;
        "Darwin arm64") target=aarch64-apple-darwin ;;
        *)
            echo "rhs: no release for $(uname -s) $(uname -m)" >&2
            exit 1
            ;;
    esac

    latest=$(curl -fsSL -o /dev/null -w '%{url_effective}' "$repo/releases/latest")
    version=${latest##*/}
    name="rhs-$version-$target"

    temp=$(mktemp -d)
    trap 'rm -rf "$temp"' EXIT
    curl -fsSL -o "$temp/rhs.tar.gz" "$repo/releases/download/$version/$name.tar.gz"
    tar -xzf "$temp/rhs.tar.gz" -C "$temp"

    if ! "$temp/$name/rhs" --version >/dev/null; then
        echo "rhs: this release does not run here. Build it with cargo instead." >&2
        exit 1
    fi

    mkdir -p "$folder"
    install -m 755 "$temp/$name/rhs" "$folder/rhs"
    echo "Installed rhs $version in $folder"

    case ":$PATH:" in
        *":$folder:"*) ;;
        *) echo "Add $folder to your PATH." ;;
    esac
}

main
