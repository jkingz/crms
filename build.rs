use std::process::Command;

fn main() {
    // Compile assets/*.ts to the .js beside each, which asset! serves (tsconfig.json).
    // The .js is git-ignored build output: browser code is written only in TypeScript.
    let tsc = Command::new("npx")
        .args(["-y", "-p", "typescript@7.0.2", "tsc", "-p", "tsconfig.json"])
        .status()
        .expect("compiling assets/*.ts needs Node's npx on PATH (README §Quick start)");
    assert!(tsc.success(), "tsc found errors in assets/*.ts");

    // Scan the package for Tailwind classes and generate the stylesheet.
    topcoat::tailwind::BuildConfig::new()
        .input("styles.css")
        .render()
        .unwrap();
}
