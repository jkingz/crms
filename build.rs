fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Scan the package for Tailwind classes and generate the stylesheet.
    topcoat::tailwind::BuildConfig::new()
        .input("styles.css")
        .render()?;
    Ok(())
}
