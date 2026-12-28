# Windows files of 28 December 2026, tried under Wine 9

Source: the code of commit 41a7979 (the files were built from the same code before the message of the commit was changed; only one test and four documents differ). Built on Linux with `Technical/packaging/windows/on_linux`. Setup program: 20,337,293 bytes, SHA-256 `0ca8bbb48f055f1927c7c558c3ec1f6bd855a3ae2e40973eda17d4cfeb63c361`.

| Check | Result |
|---|---|
| Quick checks of `test_windows.sh` | 10 of 10 |
| Per-note host, every mixture of missing channels, 70 plugins | 169 of 169 |
| clap-validator | 2,597 run, 2,088 passed, 506 skipped, 2 warnings, 1 failed: Places at the time limit of 45 s |
| pluginval, strictness 5 | 70 of 70, no complaint |

Not tried: Windows itself, Live, Push, any audio interface. Wine is not Windows.
