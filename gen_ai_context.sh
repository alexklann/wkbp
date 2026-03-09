#!/bin/zsh
rm -rf codebase.txt
(
    echo "--- PROJECT STRUCTURE ---";
    tree -I target;
    echo -e "\n--- FILE CONTENTS ---";
    git ls-files "*.rs" "*.toml" "*.md" | while read -r file; do
        echo "--- FILE: $file ---"
        cat "$file"
        echo -e "\n"
    done
) > codebase.txt
