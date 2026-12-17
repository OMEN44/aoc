#!/usr/bin/env bash
# Install Nix (single-user) and devenv in a GitHub Codespace.
# Run from the VS Code terminal:  bash install-nix-devenv.sh
# Safe to run again: steps that are already done are skipped.
set -euo pipefail

NIX_PROFILE_SCRIPT="$HOME/.nix-profile/etc/profile.d/nix.sh"

# 1. Nix. Codespaces have no systemd, so use the single-user install (no daemon).
#    The installer uses sudo once to create /nix and give it to the current user.
if ! command -v nix >/dev/null 2>&1 && [ ! -e "$NIX_PROFILE_SCRIPT" ]; then
  echo ">>> Installing Nix (single-user)"
  sh <(curl --proto '=https' --tlsv1.2 -fsSL https://nixos.org/nix/install) --no-daemon --yes
else
  echo ">>> Nix already installed"
fi

# Load Nix into this shell.
# shellcheck disable=SC1090
. "$NIX_PROFILE_SCRIPT"

# 2. Nix settings: flakes, the devenv binary cache, and no sandbox. The Codespace
#    container often lacks the user namespaces that the build sandbox needs.
mkdir -p "$HOME/.config/nix"
NIX_CONF="$HOME/.config/nix/nix.conf"
touch "$NIX_CONF"
add_conf() { grep -qxF "$1" "$NIX_CONF" || echo "$1" >> "$NIX_CONF"; }
add_conf "experimental-features = nix-command flakes"
add_conf "sandbox = false"
add_conf "extra-substituters = https://devenv.cachix.org"
add_conf "extra-trusted-public-keys = devenv.cachix.org-1:w1cLUi8dv3hnoSPGAuibQv+f9TZLr6cv/Hm9XgU50cw="

# 3. Load Nix in new VS Code terminals. These are non-login shells, which read ~/.bashrc only.
for rc in "$HOME/.bashrc" "$HOME/.zshrc"; do
  [ -f "$rc" ] || continue
  grep -qF "$NIX_PROFILE_SCRIPT" "$rc" || \
    printf '\n# Nix\n[ -e "%s" ] && . "%s"\n' "$NIX_PROFILE_SCRIPT" "$NIX_PROFILE_SCRIPT" >> "$rc"
done

# 4. devenv. The nix-env command comes from the devenv install docs.
if ! command -v devenv >/dev/null 2>&1; then
  echo ">>> Installing devenv"
  nix-env --install --attr devenv -f https://github.com/NixOS/nixpkgs/tarball/nixpkgs-unstable
else
  echo ">>> devenv already installed"
fi

# 5. Optional: direnv, which activates devenv when you cd into a project.
if ! command -v direnv >/dev/null 2>&1; then
  echo ">>> Installing direnv"
  nix-env --install --attr direnv -f https://github.com/NixOS/nixpkgs/tarball/nixpkgs-unstable
fi
grep -qF 'direnv hook bash' "$HOME/.bashrc" 2>/dev/null || \
  printf '\n# direnv\neval "$(direnv hook bash)"\n' >> "$HOME/.bashrc"

echo
nix --version
devenv version
echo
echo "Done. Open a new terminal, or run:  source ~/.bashrc"
echo "Start a project with:  devenv init && devenv shell"
