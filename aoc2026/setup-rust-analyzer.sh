#!/bin/sh
set -eu

# Findings: the repository's devenv.nix enables Rust only in the aoc26 profile.
# VS Code's extension host does not inherit that shell, so rust-analyzer must be
# launched through `devenv shell --profile aoc26` to find the matching toolchain.

workspace_dir=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
vscode_dir="$workspace_dir/.vscode"
mkdir -p "$vscode_dir"

cat > "$vscode_dir/settings.json" <<'EOF'
{
  "rust-analyzer.server.path": "${workspaceFolder}/.vscode/rust-analyzer"
}
EOF

cat > "$vscode_dir/extensions.json" <<'EOF'
{
  "recommendations": [
    "rust-lang.rust-analyzer"
  ]
}
EOF

cat > "$vscode_dir/rust-analyzer" <<'EOF'
#!/bin/sh
set -eu

workspace_dir=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
repo_dir=$(CDPATH= cd -- "$workspace_dir/.." && pwd)

cd "$repo_dir"
exec devenv shell --profile aoc26 -- rust-analyzer "$@"
EOF

chmod +x "$vscode_dir/rust-analyzer"
printf 'Rust Analyzer workspace setup written to %s\n' "$vscode_dir"
