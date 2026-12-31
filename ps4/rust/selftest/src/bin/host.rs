//! The self-test on the PC (Linux): the same cases as on the console, against the PC server on
//! this machine. Results go to the file named by the first argument (default
//! ./selftest-host.txt); settings from GM_SELFTEST_CFG if set.
//!   selftest-host [RESULTS]

fn main() {
    let mut cfg = gm_ps4_selftest::Config::ps4();
    cfg.results = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "selftest-host.txt".into());
    cfg.cfg_file = std::env::var("GM_SELFTEST_CFG").unwrap_or_else(|_| "selftest-host.cfg".into());
    cfg.scratch_dir =
        std::env::var("GM_SELFTEST_TMP").unwrap_or_else(|_| "/tmp/gm-selftest-tmp".into());
    cfg.server = "127.0.0.1".into();
    std::process::exit(gm_ps4_selftest::run(cfg));
}
