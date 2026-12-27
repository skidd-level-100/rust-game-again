#!/bin/bash
# number_rs.sh - label + line-number all .rs files in the project
clear # for debug

DIR="/root/code/basic-game-rust-2"   # project path
cd $DIR

echo "=== $DIR/README.md ==="
cat -n $DIR/README.md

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