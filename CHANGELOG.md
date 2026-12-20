# Changelog

All notable changes to glance are listed here, newest first.

## [0.5.0](https://github.com/alvgaona/glance/releases/tag/v0.5.0) - 2026-12-20

### Features

- **cli:** short names for git commands and shell completion ([21cb9cc](https://github.com/alvgaona/glance/commit/21cb9cca7cc397b35e852bb6c40ca9cadab27a09))

### Fixes

- open repositories that use sha-256 ([9dea72b](https://github.com/alvgaona/glance/commit/9dea72b80aca40d358e8881442d295602c27741f))

## [0.4.0](https://github.com/alvgaona/glance/releases/tag/v0.4.0) - 2026-11-26

### Features

- **tui:** colour code in diffs by its language ([d252db6](https://github.com/alvgaona/glance/commit/d252db61f9926eaab18de91233d8212d0280faf3))

### Fixes

- **status:** ignore submodules ([818ead1](https://github.com/alvgaona/glance/commit/818ead1a33e22e27b973b955a5ed5182d46d1eac))

### Performance

- **tui:** colour diffs as they scroll near ([2cde230](https://github.com/alvgaona/glance/commit/2cde2308e83537c8917475705b224f04440d5da1))

## [0.3.0](https://github.com/alvgaona/glance/releases/tag/v0.3.0) - 2026-11-07

### Features

- **tui:** draw diffs in glance instead of delta (#7) ([0ffc733](https://github.com/alvgaona/glance/commit/0ffc733135c008b17036f7353c59cd51853ebb48))
- **tui:** scroll long diff lines sideways on every screen ([89f5001](https://github.com/alvgaona/glance/commit/89f50016cf4d6b119f474f50e18564702f7a0d43))
- **tui:** refresh screens when the repo changes outside glance ([dce1002](https://github.com/alvgaona/glance/commit/dce1002aa5ec7d3fb22dab28afc2da94b92cd8d1))
- pass unknown commands to git (#6) ([30c576d](https://github.com/alvgaona/glance/commit/30c576de4c6089b45d3c0d475ff4ca717ea57b7c))

### Refactoring

- drop the fzf commit picker (#8) ([15a75fd](https://github.com/alvgaona/glance/commit/15a75fd01e311bda20914041fc8d74c9b2a0fa52))

### Documentation

- alias glance as g ([f304d42](https://github.com/alvgaona/glance/commit/f304d42952bee4178d94af3ba1f32d59c87602b7))

## [0.2.0](https://github.com/alvgaona/glance/releases/tag/v0.2.0) - 2026-11-06

### Features

- **cli:** help in glance's colours, with examples for every command ([85961ff](https://github.com/alvgaona/glance/commit/85961ffbf9bc33ce1d7b59ce4e625eacb426fe8f))
- **blame:** each line with the commit that last changed it ([0cc5773](https://github.com/alvgaona/glance/commit/0cc5773ddd497e50967c42fe6ab2285b9f383cb2))
- **diff:** left and right arrows scroll long lines sideways ([4ffe6bc](https://github.com/alvgaona/glance/commit/4ffe6bcb2917f6e7668ae762a1fae531611444dc))
- **add:** delta draws the diff when it's installed ([69b0dde](https://github.com/alvgaona/glance/commit/69b0ddefd9995dce73f0e736c4761ddbede3924d))
- **log:** n/N jump between hunks, and a click on a sidebar file goes to its diff ([bff4ee5](https://github.com/alvgaona/glance/commit/bff4ee56f231ed724724cf71eaa0c81527200ffa))
- **tui:** the footer names i for the sidebar on wide screens ([70220c7](https://github.com/alvgaona/glance/commit/70220c72c7d8a7e696c31a83dcb28d5385723197))
- panes sized to their content, and a sidebar on wide screens (#5) ([0998192](https://github.com/alvgaona/glance/commit/099819276a821a3242479dff15c02cd3887e4653))
- glance diff and glance show, drawn by delta (#4) ([09ea724](https://github.com/alvgaona/glance/commit/09ea724c19615b3c98ee82a9f1ade2e15152843a))

### Fixes

- **blame:** take a commit before the file, and say what's wrong before the screen opens ([f22c55c](https://github.com/alvgaona/glance/commit/f22c55cecb8aca84371b52f94c227aeeef2ddac9))

### Refactoring

- functional core, and fixes from a full audit (#3) ([b8070da](https://github.com/alvgaona/glance/commit/b8070da602c73f02626b38edc0a9a87e3f9bfdf7))

## [0.1.0](https://github.com/alvgaona/glance/releases/tag/v0.1.0) - 2026-11-05

### Features

- rename the command to glance, published as glance-git ([a42d2d4](https://github.com/alvgaona/glance/commit/a42d2d4d05a56917afa7c022b3701f8199ac2490))
- resolve conflicts in gg add ([55f6828](https://github.com/alvgaona/glance/commit/55f6828ac35cbb94b0d6cc6a981786528a101b85))
- stage single lines of a hunk in gg add ([5206d66](https://github.com/alvgaona/glance/commit/5206d6615055aa4e17b2fa6fd120aed5127e0df8))
- commit and amend from gg add ([73a6f31](https://github.com/alvgaona/glance/commit/73a6f317c0ba316a344abfd22f1386e1984adb83))
- stage, unstage and discard single hunks in gg add ([0f063d2](https://github.com/alvgaona/glance/commit/0f063d22bec7b115ec6c6bc3fd86807be534fcf8))
- gg add staging screen ([da81dac](https://github.com/alvgaona/glance/commit/da81dac6695faa0e8574b15447e96b770b1fbc76))
- staging reads and writes for gg add ([79f8b81](https://github.com/alvgaona/glance/commit/79f8b81faa06f806a344c3e929fae70b19e8a6b0))
- gg remote ([4c759b0](https://github.com/alvgaona/glance/commit/4c759b0020c437412701fde85bab1c64f4a72b48))

### Fixes

- size dialogs and toasts to their wrapped text ([5c6821e](https://github.com/alvgaona/glance/commit/5c6821e0d0f057d733cdaa0a3c0e4816fed6e09e))
- stash picked files from a subfolder ([260c275](https://github.com/alvgaona/glance/commit/260c275a6cbaa0535f971a152c2ed9436ce53314))
- gg stash and gg wt crash in short terminals ([2ccf6f0](https://github.com/alvgaona/glance/commit/2ccf6f071a16ae907cf236cd1c54864a68a1301f))

### Refactoring

- shared changed-file lists in panels/changes ([5900c84](https://github.com/alvgaona/glance/commit/5900c845458cc2bd88778c0f96f31767907671ea))
- split the big screens by job ([ab96a68](https://github.com/alvgaona/glance/commit/ab96a687e888d0dc4ed3716ae1f3d40087404e95))
- move screens into tui/screens and the diff panel into tui/panels ([cec7e3c](https://github.com/alvgaona/glance/commit/cec7e3c2ba0d2ae38e3e551b089f14599a30a520))
- share list scrolling and details scroll ([4f753de](https://github.com/alvgaona/glance/commit/4f753deb0811da522dd9dd12fed7fed616b4941f))
- split widgets into tui/kit ([444c711](https://github.com/alvgaona/glance/commit/444c7113cd3ff75f432adbe0c09a3fb01a48dc01))
- one event loop for every screen ([c76a453](https://github.com/alvgaona/glance/commit/c76a4538d7c82f067c1f4c2f59b7d2f28a7eee8b))
- move git writes into git/ ([a66b611](https://github.com/alvgaona/glance/commit/a66b611852322bb8ce09444db153fd77d5bad66b))
- reorganize modules by responsibility ([a12e1b4](https://github.com/alvgaona/glance/commit/a12e1b4a861441430e6ae7d596f586d03e532f02))

### Documentation

- clearer install section, no semicolons ([52c3dec](https://github.com/alvgaona/glance/commit/52c3decdb9d3a68df8a3bd10ace8d8c6a393ca4e))
- readme, contributing guide, issue and PR templates ([99361d9](https://github.com/alvgaona/glance/commit/99361d90696cbdfb9deebdb0db7adeba1b625cb0))

### Build and CI

- release notes cover everything since the last stable tag ([31e80cf](https://github.com/alvgaona/glance/commit/31e80cf7131f4db9a32880be1baaadb6be53c90d))
- lowercase short job names, fix setup-pixi and msrv refs ([ddfc16f](https://github.com/alvgaona/glance/commit/ddfc16f1d38225b3e6402274fd0f3757029a3142))
- let pre-release tags pass the version check ([b333435](https://github.com/alvgaona/glance/commit/b33343541c62e55d7bb0b0a6b38dce12d055f660))
- checks on every push, releases from tags, dependabot ([d06adb5](https://github.com/alvgaona/glance/commit/d06adb50483e117296b58c5024841ff73fa182f4))
- dev tools with pixi, lefthook, commitlint and git-cliff ([649bdf1](https://github.com/alvgaona/glance/commit/649bdf1d0c4fdaeb6bb03f22bf7c226cdaa465b4))
