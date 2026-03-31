fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_build::configure()
        // Tells tonic-build to generate serde derives on our generated proto types!
        .type_attribute(".", "#[derive(serde::Serialize, serde::Deserialize)]")
        .compile(
            &["../contracts/authz_ast.proto"],
            &["../contracts/"],
        )?;
    Ok(())
}
