fn main() {
    // `sqlx::migrate!` embeds these; rebuild when one is added.
    println!("cargo:rerun-if-changed=migrations");
    // Scan the package for Tailwind classes and generate the stylesheet.
    topcoat::tailwind::BuildConfig::new()
        .input("styles.css")
        .render()
        .unwrap();
}
