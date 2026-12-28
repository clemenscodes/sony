{
  name = "sony_core_dictionary";
  compilationPaths = [ "crates/sony/core/dictionary/assets" ];
  compilationTargets = {
    web_assembly = "wasm32v1-none";
  };
}
