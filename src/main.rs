#![cfg(not(windows))]

use file_server::{Args, run_with_args};

fn main() {
    let args: Args = argp::parse_args_or_exit(argp::DEFAULT);

    run_with_args(args);
}
