//! Bill of materials for a plain-text list of LCSC IDs.
use crate::error::{AppError, Result};
use serde_json::Value;
use std::path::Path;

pub async fn export(input: &Path, output: &Path, english: bool, force: bool) -> Result<()> {
    let ids = crate::batch::parse_lcsc_ids(&std::fs::read_to_string(input)?);
    if ids.is_empty() {
        return Err(AppError::Other("No LCSC IDs in BOM input".into()));
    }
    let format = crate::text_export::report_format(input, output, force)?;
    let rows = load_bom_metadata(&ids, english).await;
    let missing = rows
        .iter()
        .filter(|row| row.mpn.is_empty() && row.description.is_empty())
        .count();
    crate::text_export::write(output, &bom_table(&rows).encode(format))?;
    println!(
        "BOM saved: {} | Parts: {} | Metadata unavailable: {missing}",
        output.display(),
        rows.len()
    );
    Ok(())
}

fn bom_table(metadata: &[BomRow]) -> crate::text_export::Table {
    let headers = "lcsc_id,quantity,mpn,manufacturer,description,package,datasheet_url,component_url,metadata_status"
        .split(',').map(str::to_owned).collect();
    let rows = metadata
        .iter()
        .map(|row| {
            let status = if row.mpn.is_empty() && row.description.is_empty() {
                "unavailable"
            } else {
                "available"
            };
            vec![
                row.lcsc_id.clone(),
                "1".into(),
                row.mpn.clone(),
                row.manufacturer.clone(),
                row.description.clone(),
                row.package_name.clone(),
                row.datasheet_url.clone(),
                format!("https://www.lcsc.com/product-detail/{}.html", row.lcsc_id),
                status.into(),
            ]
        })
        .collect();
    crate::text_export::Table { headers, rows }
}

#[derive(Default)]
struct BomRow {
    lcsc_id: String,
    mpn: String,
    manufacturer: String,
    description: String,
    package_name: String,
    datasheet_url: String,
}

async fn load_bom_metadata(ids: &[String], english: bool) -> Vec<BomRow> {
    let lcsc_client = if english {
        Some(crate::lcsc::LcscClient::new())
    } else {
        None
    };
    let lceda_client = crate::lceda::LcedaClient::new();
    let mut rows = Vec::new();
    for id in ids {
        let row = if let Some(client) = &lcsc_client {
            match client.product_detail(id).await {
                Ok(product) => BomRow {
                    lcsc_id: id.clone(),
                    mpn: product.mpn.unwrap_or_default(),
                    manufacturer: product.manufacturer.unwrap_or_default(),
                    description: product.description.unwrap_or_default(),
                    package_name: product
                        .properties
                        .iter()
                        .find(|property| property.name.eq_ignore_ascii_case("package"))
                        .map(|property| property.value.clone())
                        .unwrap_or_default(),
                    datasheet_url: product.datasheet_url.unwrap_or_default(),
                },
                Err(_) => BomRow {
                    lcsc_id: id.clone(),
                    ..Default::default()
                },
            }
        } else {
            match lceda_client.select_item(id, 1).await {
                Ok(item) => BomRow {
                    lcsc_id: id.clone(),
                    mpn: attribute_text(&item.raw, "Manufacturer Part"),
                    manufacturer: item.manufacturer.clone(),
                    description: first_non_empty([
                        attribute_text(&item.raw, "LCSC Part Name"),
                        value_text(&item.raw, &["description"]),
                        item.display_name().to_string(),
                    ]),
                    package_name: first_non_empty([
                        attribute_text(&item.raw, "Package"),
                        attribute_text(&item.raw, "Supplier Footprint"),
                        attribute_text(&item.raw, "Footprint"),
                    ]),
                    datasheet_url: attribute_text(&item.raw, "Datasheet"),
                },
                Err(_) => BomRow {
                    lcsc_id: id.clone(),
                    ..Default::default()
                },
            }
        };
        rows.push(row);
    }
    rows
}

fn attribute_text(value: &Value, name: &str) -> String {
    value
        .get("attributes")
        .and_then(Value::as_object)
        .and_then(|attrs| attrs.get(name))
        .and_then(value_to_csv_text)
        .unwrap_or_default()
}

fn value_text(value: &Value, path: &[&str]) -> String {
    let mut current = value;
    for key in path {
        let Some(next) = current.get(*key) else {
            return String::new();
        };
        current = next;
    }
    value_to_csv_text(current).unwrap_or_default()
}

fn value_to_csv_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn first_non_empty(values: impl IntoIterator<Item = String>) -> String {
    values
        .into_iter()
        .find(|value| !value.trim().is_empty())
        .unwrap_or_default()
}

pub(crate) fn csv_field(value: &str) -> String {
    // Quoting alone does not prevent spreadsheets interpreting formulas.
    let trimmed = value.trim_start();
    let safe = if trimmed.starts_with(['=', '+', '-', '@']) || value.starts_with(['\t', '\r', '\n'])
    {
        format!("'{value}")
    } else {
        value.to_owned()
    };
    let escaped = safe.replace('"', "\"\"");
    format!("\"{}\"", escaped)
}

#[cfg(test)]
mod csv_tests {
    use super::*;

    #[test]
    fn missing_rows_keep_the_requested_id_and_quantity() {
        let row = BomRow {
            lcsc_id: "C2040".into(),
            ..Default::default()
        };
        let table = bom_table(&[row]);
        assert_eq!(&table.rows[0][..2], ["C2040", "1"]);
        assert_eq!(table.rows[0].last().unwrap(), "unavailable");
    }

    #[test]
    fn csv_preserves_unicode_quotes_and_blocks_formulas() {
        assert_eq!(
            csv_field("中文,\"quoted\"\nline"),
            "\"中文,\"\"quoted\"\"\nline\""
        );
        assert_eq!(csv_field(" =HYPERLINK(1)"), "\"' =HYPERLINK(1)\"");
        assert_eq!(csv_field("C2040"), "\"C2040\"");
    }
}
