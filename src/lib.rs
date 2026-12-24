//! Entraînement et LoRA : la forme de l'API, sans moteur pour l'instant.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoraApplyRequest {
    pub base_model_path: String,
    pub lora_adapter_path: String,
    #[serde(default = "echelle_par_defaut")]
    pub scale: f32,
}

fn echelle_par_defaut() -> f32 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoraApplyResult {
    pub success: bool,
    pub adapter_loaded: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantizeRequest {
    pub model_path: String,
    pub quant_type: String, // "q4_k_m", "q8_0"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantizeResult {
    pub output_path: String,
    pub original_size_gb: f32,
    pub quantized_size_gb: f32,
}

/// Non implémenté. La signature est conservée pour que l'interface et le
/// serveur MCP gardent leur forme, mais l'appel échoue franchement plutôt
/// que de fabriquer un résultat.
pub async fn apply_lora(_req: LoraApplyRequest) -> Result<LoraApplyResult, String> {
    Err(
        "L'application d'un adaptateur LoRA n'est pas possible : ce morph ne charge aucun poids."
            .into(),
    )
}

/// Non implémenté. La signature est conservée pour que l'interface et le
/// serveur MCP gardent leur forme, mais l'appel échoue franchement plutôt
/// que de fabriquer un résultat.
pub async fn quantize_model(_req: QuantizeRequest) -> Result<QuantizeResult, String> {
    Err("La quantification n'est pas possible : ce morph n'embarque aucun quantificateur.".into())
}
