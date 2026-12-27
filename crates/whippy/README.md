# whippy

Run `cargo run -p whippy -- [directory] [--message-format=json]` on a locked Cargo workspace. All members and eligible host targets are scanned offline. Exit 1 reports findings, 2 indicates setup or usage failure and 3 indicates incomplete coverage without findings. Exit 0 requires complete coverage for a scan. `--lint-status` prints the generated coverage table. Run `cargo test -p whippy -- --test-threads=1` for command tests.
