use serde::{Deserialize, Serialize};
use tokio::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductVariant {
    #[serde(default)] pub name: String,
    #[serde(default, rename = "priceUsd")] pub price_usd: Option<f64>,
    #[serde(default)] pub sku: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    #[serde(default)] pub id: String,
    #[serde(default)] pub name: String,
    #[serde(default)] pub folder: Option<String>,
    #[serde(default)] pub image: Option<String>,
    #[serde(default)] pub description: Option<String>,
    #[serde(default)] pub variants: Vec<ProductVariant>,
}

pub async fn load_products(path: &str) -> anyhow::Result<Vec<Product>> {
    let raw = fs::read_to_string(path).await?;
    if let Ok(products) = serde_json::from_str::<Vec<Product>>(&raw) {
        return Ok(products);
    }
    #[derive(Deserialize)]
    struct Wrapped { products: Vec<Product> }
    Ok(serde_json::from_str::<Wrapped>(&raw)?.products)
}
