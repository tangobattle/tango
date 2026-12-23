fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut prost_config = prost_build::Config::new();
    prost_config.type_attribute("tango.replay.protos.replay11.Metadata", "#[derive(serde::Serialize)]");
    prost_config.type_attribute(
        "tango.replay.protos.replay11.Metadata.Side",
        "#[derive(serde::Serialize)]",
    );
    prost_config.type_attribute(
        "tango.replay.protos.replay11.Metadata.GameInfo",
        "#[derive(serde::Serialize)]",
    );
    prost_config.type_attribute(
        "tango.replay.protos.replay11.Metadata.GameInfo.Patch",
        "#[derive(serde::Serialize)]",
    );
    prost_config.type_attribute(
        "tango.replay.protos.replay11.Metadata.GameInfo.SimVersion",
        "#[derive(serde::Serialize)]",
    );
    prost_config.compile_protos(&["src/protos/replay11.proto"], &["src/"])?;

    Ok(())
}
