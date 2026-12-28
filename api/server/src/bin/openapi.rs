use std::io::Write;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let yaml = plan_trip_server::http::openapi().to_yaml()?;
    std::io::stdout().write_all(yaml.as_bytes())?;
    Ok(())
}
