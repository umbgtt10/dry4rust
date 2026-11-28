# Copyright (c) 2026 Matjaz Domen Pecan
# Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
# Licensed under the MIT License
# SPDX-License-Identifier: MIT

# just looks for a POSIX `sh` on Windows and there is not reliably one on PATH:
# Git for Windows ships sh.exe without putting it there, and a resolvable
# bash.exe may belong to WSL, a separate toolchain. PowerShell is the one shell
# guaranteed present. Only recipe bodies are shell-interpreted, so this affects
# Windows alone; the Linux and macOS runners use just's default `sh`.
set windows-shell := ["powershell.exe", "-NoLogo", "-NoProfile", "-Command"]

# Set by just itself rather than per recipe line, so it reaches whichever shell
# runs the body without needing sh and PowerShell syntax for the same thing.
export RUSTFLAGS := "-D warnings"

# CI fails on drift instead of silently rewriting files nobody is there to
# review; a local run still formats in place.
fmt_mode := if env('CI', '') != '' { '--check' } else { '' }

default:
    @just --list

# Every commit message gains core's grip and braintax, scored as staged, by the
# commit-msg hook in .githooks/. Once a clone.
hooks:
    git config core.hooksPath .githooks

# The lock file to the newest compatible version of every dependency, while
# the tools are in development. A cargo built-in, so stage 1 still needs none of
# the house tools; it does need the network. Commit what it moves on its own.
sync:
    cargo xtask sync

# Formatting, clippy and tests -- cargo built-ins only, so it works on a fresh
# checkout with none of the house tools installed.
stage1: sync
    cargo fmt {{fmt_mode}}
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace

# The technology-free core, house rules, unused dependencies, duplication, CRAP,
# mirrored tests, file risk and the dependencies' advisories, licences and
# sources, run in that order. The core's gate runs first because its fix moves
# code into cli; stern runs next because its corrections are renames, file moves
# and directory splits: a layout it is about to reject is one the others would
# have measured for nothing. cargo-deny runs last: the advisory database can turn
# it red with nothing here changed.
stage2:
    cargo xtask stage2

# The upgrades ripe4rust finds ripe, to ask about or not yet; it applies nothing.
ripe:
    cargo ripe4rust plan
