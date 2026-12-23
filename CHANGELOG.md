# Changelog

All notable changes to this project will be documented in this file.

## [0.4.0] - 2026-12-23

### 🚀 Features

- Add integration tests and updates
- Improve performance with async processing and efficient data structures
- Enhance monitor UI with theme system and responsive layouts
- Add interactive init command for configuration setup
- Add env_file support for loading environment variables (#53)
- Add auto workdir (#54)
- Add multi-workspace support to init command (#56)
- [**breaking**] Watcher builder API, monorepo-aware init, and CI that actually runs the tests (#59)

### 🐛 Bug Fixes

- Improve bin_path resolution to be relative to workspace directory (#55)
- Stop process::exit from truncating the test suite; docs, lint & fmt cleanup (#57)
- Watch workspaces whose command never exits (#63)
- Update crossbeam-channel to fix a double free (CVE-2025-4574)

### 📚 Documentation

- Clean up README badges and formatting
- Update README with new image and features
- Add CLAUDE.md with build commands and architecture notes (#58)
- Document CLI flags, config gotchas and library tuning in README (#60)
- Move agent instructions to AGENTS.md (#62)

### ⚙️ Miscellaneous Tasks

- *(ci)* Remove commented-out jobs and matrix targets (#61)
- Move macOS jobs from the retired macos-14 runner to macos-26 (#64)

## [0.3.12] - 2025-04-13

### 🐛 Bug Fixes

- Remove markdown link syntax from URLs in Homebrew workflow

### ⚙️ Miscellaneous Tasks

- Add homebrew formula for rustywatch v0.3.0
- Add GitHub Actions workflow to update Homebrew formula on release
- Move homebrew workflow file to workflows directory
- Add release info step to extract version and tarball details for Homebrew formula
- Remove unnecessary comment from homebrew workflow file

## [0.3.0] - 2025-04-13

### ⚙️ Miscellaneous Tasks

- *(web)* Add favicon and adjust layout
- Adjust hero layout components
- Add process monitoring dashboard with TUI interface
- Add service tracking to monitor specific processes from rustywatch.yaml config

## [0.2.11] - 2024-10-08

### ⚙️ Miscellaneous Tasks

- Add examples
- *(benches)* Add benchmark cli
- *(tests)* Add integration tests
- Tidy up dependencies
- *(web)* Refactor web layout
- *(web)* Fix typo
- *(web)* Fix ci error
- Reducing size with remove validation package
- Fix typo

### Examples

- Add README.md

### Web

- New design of RustyWatch web
- Adjust content
- Fix error build astro
- Uninstall unused deps
- Adjust gtm source
- Adjust readme
- Adjust responsive capability in image gif

## [0.2.10] - 2024-10-05

### 🐛 Bug Fixes

- Resolve error reload

## [0.2.9] - 2024-10-04

### 📚 Documentation

- Update readme

### ⚙️ Miscellaneous Tasks

- Remove timeout in notify
- Refactor module config
- Change warn! to info
- Change type cli --cmd from string to array
- *(web)* Adjust reference.md

### Release

- V0.2.9

### Web

- Update asciinema

## [0.2.8] - 2024-10-03

### 🚜 Refactor

- Simplify main.rs
- Simplify naming convention
- Simplify naming convention in mod/config

### 📚 Documentation

- Update readme

### ⚙️ Miscellaneous Tasks

- Refactor with clean up watch/mod.rs
- Add more testing
- Rewrite watch to notify
- Remove test in watch/mod.rs
- Refactor lib.rs to use pattern matching
- Fix cargo clippy

## [0.2.7] - 2024-09-27

### 🐛 Bug Fixes

- Fix bug error in command --bin-arg

## [0.2.6] - 2024-09-27

### 📚 Documentation

- *(web)* Adjust documentation

### ⚡ Performance

- Improve performance with remove clone()

### Release

- v0.2.6

## [0.2.5] - 2024-09-25

### 🐛 Bug Fixes

- CLI cmd can't changed from the CLI

### 📚 Documentation

- Fix wrong config
- Adjust example config in README.md
- Adjust example config in README.md
- Fix typo in config
- Update readme
- Add web rustywatch
- *(web)* Add examples documentation
- *(web)* Simplify guides.md

### ⚙️ Miscellaneous Tasks

- Refactor main.rs and lib.rs

## [0.2.4] - 2024-09-24

### 🚀 Features

- Enhanced command to support multiple type string and array of string

### 📚 Documentation

- Adjust README.md

### ⚙️ Miscellaneous Tasks

- Adjust error log
- Update patch v0.2.4

## [0.2.3] - 2024-09-23

### ⚙️ Miscellaneous Tasks

- Add more testing
- Add ignore capability to filter dir
- Add validation

## [0.2.2] - 2024-09-23

### 📚 Documentation

- Adjust readme
- Fix typo

### ⚙️ Miscellaneous Tasks

- Skip cd for macos
- Refactor mod watch

## [0.2.1] - 2024-09-23

### ⚙️ Miscellaneous Tasks

- Add git-cliff for doc CHANGELOG.md
- Increase patch of version to v0.2.1
- Move out FUNDING.yml and PR template

## [0.2.0] - 2024-09-22

### 📚 Documentation

- Update readme

### ⚙️ Miscellaneous Tasks

- Update version

## [0.1.8-beta.1] - 2024-09-22

### 📚 Documentation

- Update readme

## [0.1.8] - 2024-09-22

### 🚀 Features

- Add mod config

### 🐛 Bug Fixes

- Typo

### ⚙️ Miscellaneous Tasks

- Refactor to increase unit tests
- Add tests in lib.rs
- Add config options and refactor mod watch
- Set cmd ignore as optional
- Add windows support
- Enable to reload in first starting
- Increase to v0.1.8
- Add more testing
- Skip testing fail

## [0.1.7-beta.2] - 2024-09-21

### ⚙️ Miscellaneous Tasks

- Tidy up docs and add code coverage in github actions
- Update Cargo.lock

## [0.1.7-beta.1] - 2024-09-21

### ⚙️ Miscellaneous Tasks

- v0.1.7

## [0.1.6-beta.1] - 2024-09-21

### ⚙️ Miscellaneous Tasks

- Clean up unused deps

## [0.1.5-beta.1] - 2024-09-21

### 🚀 Features

- Add flag path-bin for handle hot reload binary
- Simplify fn binary_exists

### 📚 Documentation

- Adjust readme to add new docs

### ⚙️ Miscellaneous Tasks

- Refactor log formatter

### Release

- v0.1.5

## [0.1.4] - 2024-09-20

### ⚙️ Miscellaneous Tasks

- Change info!() to use println!() for stdout and stderr

## [0.1.3] - 2024-09-20

### 🚀 Features

- Add feature ignore

### ⚙️ Miscellaneous Tasks

- Remove static live time

## [0.1.2] - 2024-09-20

### 📚 Documentation

- Add video
- Add asciinema demo
- Adjust readme

### ⚙️ Miscellaneous Tasks

- Remove unused logs
- Fix lints error

## [0.1.1] - 2024-09-20

### 📚 Documentation

- Add labels and add stderr output
- Fix error build

### ⚙️ Miscellaneous Tasks

- Release v0.1.1
- Fix typo in ci.yml

## [0.1.0-beta.1] - 2024-09-20

### 📚 Documentation

- Add readme for documentation
- Add labels and update readme

### ⚙️ Miscellaneous Tasks

- Add logger
- Add release.yml
- Adjust release.yml
- Adjust release.yml
- Adjust release.yml
- Adjust ci and add cd
- Add apache license and changelog document
- Skip gpg
- Skip generate changelog
- Add windows support
- Setup cd for all features
- Mv logger to logger.rs

<!-- generated by git-cliff -->
