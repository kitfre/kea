//! Compiled into the native host, never interpreted from guest data.
use crate::setup::{Artifact, Recipe};

const MIC: &str = "sherpa-onnx-microphone";

// k2-fsa/sherpa-onnx release assets 854987615 and 470962719 (GitHub SHA-256).
pub(super) static VOICE: Recipe = Recipe {
    local: "voice",
    executable: MIC,
    artifacts: &[
        Artifact {
            name: "Sherpa microphone",
            url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/v2.0.4/sherpa-onnx-v2.0.4-linux-x64-static.tar.bz2",
            bytes: 433_899_363,
            sha256: "a2e7e02c39c31727f3066361c211f588c42c0a3eb8cd0554695fcb3f7b73142f",
            prefix: "sherpa-onnx-v2.0.4-linux-x64-static/bin",
            files: &[MIC],
        },
        Artifact {
            name: "Nemotron model",
            url: "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/sherpa-onnx-nemotron-3.5-asr-streaming-0.6b-160ms-int8-2026-06-11.tar.bz2",
            bytes: 475_273_363,
            sha256: "a81909a1780d84cff16d73c15e13e67d9d81d8839faf14870d507d8499f7a61a",
            prefix: "sherpa-onnx-nemotron-3.5-asr-streaming-0.6b-160ms-int8-2026-06-11",
            files: &[
                "encoder.int8.onnx",
                "decoder.int8.onnx",
                "joiner.int8.onnx",
                "tokens.txt",
            ],
        },
    ],
};
