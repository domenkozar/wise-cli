use serde::{Deserialize, Serialize};

// --- Profiles ---

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: u64,
    #[serde(rename = "type")]
    pub profile_type: String, // PERSONAL or BUSINESS
    pub full_name: Option<String>,
    pub details: Option<ProfileDetails>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDetails {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub name: Option<String>, // business name
}

impl Profile {
    pub fn display_name(&self) -> String {
        if let Some(ref d) = self.details {
            if let Some(ref name) = d.name {
                return name.clone();
            }
            match (&d.first_name, &d.last_name) {
                (Some(f), Some(l)) => return format!("{f} {l}"),
                _ => {}
            }
        }
        self.full_name.clone().unwrap_or_else(|| self.id.to_string())
    }
}

// --- Balances ---

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Balance {
    pub id: u64,
    pub currency: String,
    #[serde(rename = "type")]
    pub balance_type: String,
    pub amount: Amount,
    pub name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Amount {
    pub value: f64,
    pub currency: String,
}

// --- Rates ---

#[derive(Debug, Deserialize)]
pub struct Rate {
    pub rate: f64,
    pub source: String,
    pub target: String,
    pub time: String,
}

// --- Recipients ---

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recipient {
    pub id: u64,
    pub profile: Option<u64>,
    pub account_holder_name: String,
    pub currency: String,
    #[serde(rename = "type")]
    pub account_type: String,
    pub active: bool,
}

// --- Quotes ---

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuoteRequest {
    pub source_currency: String,
    pub target_currency: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_amount: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_amount: Option<f64>,
    pub profile: u64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Quote {
    pub id: String,
    pub source_currency: String,
    pub target_currency: String,
    pub source_amount: f64,
    pub target_amount: f64,
    pub rate: f64,
    pub fee: f64,
    pub status: String,
}

// --- Transfers ---

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferRequest {
    pub target_account: u64,
    pub quote_uuid: String,
    pub customer_transaction_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<TransferDetails>,
}

#[derive(Debug, Serialize)]
pub struct TransferDetails {
    pub reference: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transfer {
    pub id: u64,
    pub status: String,
    pub source_currency: String,
    pub target_currency: String,
    pub source_value: f64,
    pub target_value: f64,
    pub rate: f64,
    pub created: String,
    pub reference: Option<String>,
}

// --- Statements ---

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatementResponse {
    pub account_holder: Option<AccountHolder>,
    pub transactions: Vec<StatementTransaction>,
    pub start_of_statement_balance: Option<Amount>,
    pub end_of_statement_balance: Option<Amount>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountHolder {
    pub first_name: Option<String>,
    pub last_name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatementTransaction {
    pub date: String,
    pub amount: Amount,
    pub total_fees: Amount,
    pub running_balance: Amount,
    pub reference_number: String,
    #[serde(rename = "type")]
    pub txn_type: String,
    pub details: StatementDetails,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatementDetails {
    pub description: String,
    #[serde(rename = "type")]
    pub detail_type: Option<String>,
    pub sender_name: Option<String>,
    pub recipient_name: Option<String>,
}
