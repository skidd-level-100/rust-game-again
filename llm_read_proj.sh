#!/bin/bash
clear # for debug

DIR="/root/code/basic-game-rust-2"   # project path
cd $DIR

find "$DIR" -name "*.md" -type f | sort | while read -r file; do
    echo "=== $file ==="
    cat -n "$file"
    echo ""
done

find "$DIR" -name "*.toml" -type f | sort | while read -r file; do
    echo "=== $file ==="
    cat -n "$file"
    echo ""
done

find "$DIR" -name "*.rs" -type f | sort | while read -r file; do
    echo "=== $file ==="
    cat -n "$file"
    echo ""
done
