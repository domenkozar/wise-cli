use crate::client::WiseClient;
use crate::types::*;
use anyhow::Result;
use chrono::Utc;
use tabled::{Table, Tabled};
use uuid::Uuid;

pub async fn resolve_profile(client: &WiseClient) -> Result<u64> {
    let profiles: Vec<Profile> = client.get("/v2/profiles").await?;
    let profile = profiles
        .iter()
        .find(|p| p.profile_type == "BUSINESS")
        .or(profiles.first());
    profile
        .map(|p| p.id)
        .ok_or_else(|| anyhow::anyhow!("No profiles found"))
}

pub async fn profiles(client: &WiseClient) -> Result<()> {
    let profiles: Vec<Profile> = client.get("/v2/profiles").await?;

    #[derive(Tabled)]
    struct Row {
        id: u64,
        #[tabled(rename = "type")]
        profile_type: String,
        name: String,
    }

    let rows: Vec<Row> = profiles
        .iter()
        .map(|p| Row {
            id: p.id,
            profile_type: p.profile_type.clone(),
            name: p.display_name(),
        })
        .collect();

    println!("{}", Table::new(rows));
    Ok(())
}

pub async fn balances(
    client: &WiseClient,
    profile_id: u64,
    currency: Option<String>,
) -> Result<()> {
    let balances: Vec<Balance> = client
        .get(&format!(
            "/v4/profiles/{profile_id}/balances?types=STANDARD,SAVINGS"
        ))
        .await?;

    let filtered: Vec<&Balance> = balances
        .iter()
        .filter(|b| {
            currency
                .as_ref()
                .map_or(true, |c| b.currency.eq_ignore_ascii_case(c))
        })
        .collect();

    #[derive(Tabled)]
    struct Row {
        id: u64,
        currency: String,
        balance: String,
        #[tabled(rename = "type")]
        bal_type: String,
        name: String,
    }

    let rows: Vec<Row> = filtered
        .iter()
        .map(|b| Row {
            id: b.id,
            currency: b.currency.clone(),
            balance: format!("{:.2}", b.amount.value),
            bal_type: b.balance_type.clone(),
            name: b.name.clone().unwrap_or_default(),
        })
        .collect();

    println!("{}", Table::new(rows));
    Ok(())
}

pub async fn statement(
    client: &WiseClient,
    profile_id: u64,
    balance_id: u64,
    from: &str,
    to: &str,
    format: &str,
    output: Option<String>,
) -> Result<()> {
    let ext = match format {
        "json" => "json",
        "csv" => "csv",
        "pdf" => "pdf",
        "xlsx" => "xlsx",
        "xml" | "camt053" => "xml",
        "mt940" => "mt940",
        "qif" => "qif",
        _ => anyhow::bail!("Unsupported format: {format}. Use json, csv, pdf, xlsx, xml, mt940, qif"),
    };

    let interval_start = format!("{from}T00:00:00.000Z");
    let interval_end = format!("{to}T23:59:59.999Z");
    let path = format!(
        "/v1/profiles/{profile_id}/balance-statements/{balance_id}/statement.{ext}\
         ?intervalStart={interval_start}&intervalEnd={interval_end}&type=COMPACT"
    );

    match format {
        "json" => {
            let stmt: StatementResponse = client.get(&path).await?;

            if let (Some(start), Some(end)) =
                (&stmt.start_of_statement_balance, &stmt.end_of_statement_balance)
            {
                println!(
                    "Period: {from} → {to}  |  Opening: {:.2} {}  |  Closing: {:.2} {}",
                    start.value, start.currency, end.value, end.currency
                );
                println!();
            }

            #[derive(Tabled)]
            struct Row {
                date: String,
                description: String,
                amount: String,
                running: String,
                reference: String,
            }

            let rows: Vec<Row> = stmt
                .transactions
                .iter()
                .map(|t| Row {
                    date: t.date.get(..10).unwrap_or(&t.date).to_string(),
                    description: t.details.description.clone(),
                    amount: format!("{:+.2} {}", t.amount.value, t.amount.currency),
                    running: format!("{:.2}", t.running_balance.value),
                    reference: t.reference_number.clone(),
                })
                .collect();

            println!("{}", Table::new(rows));
        }
        "pdf" | "xlsx" => {
            let bytes = client.get_bytes(&path).await?;
            let out = output
                .unwrap_or_else(|| format!("wise-statement-{balance_id}-{from}-{to}.{ext}"));
            std::fs::write(&out, bytes)?;
            println!("Written to {out}");
        }
        _ => {
            let text = client.get_text(&path).await?;
            if let Some(out) = output {
                std::fs::write(&out, &text)?;
                println!("Written to {out}");
            } else {
                println!("{text}");
            }
        }
    }

    Ok(())
}

pub async fn rate(client: &WiseClient, source: &str, target: &str) -> Result<()> {
    let rates: Vec<Rate> = client
        .get(&format!("/v1/rates?source={source}&target={target}"))
        .await?;

    if let Some(r) = rates.first() {
        println!("1 {} = {:.6} {}  ({})", r.source, r.rate, r.target, r.time);
    } else {
        println!("No rate found for {source} → {target}");
    }

    Ok(())
}

pub async fn recipients(
    client: &WiseClient,
    profile_id: u64,
    currency: Option<String>,
) -> Result<()> {
    let mut path = format!("/v2/accounts?profileId={profile_id}");
    if let Some(ref c) = currency {
        path.push_str(&format!("&currency={c}"));
    }

    let recipients: Vec<Recipient> = client.get(&path).await?;

    #[derive(Tabled)]
    struct Row {
        id: u64,
        name: String,
        currency: String,
        #[tabled(rename = "type")]
        account_type: String,
    }

    let rows: Vec<Row> = recipients
        .iter()
        .filter(|r| r.active)
        .map(|r| Row {
            id: r.id,
            name: r.account_holder_name.clone(),
            currency: r.currency.clone(),
            account_type: r.account_type.clone(),
        })
        .collect();

    println!("{}", Table::new(rows));
    Ok(())
}

pub async fn quote(
    client: &WiseClient,
    profile_id: u64,
    source: &str,
    target: &str,
    amount: f64,
    is_target_amount: bool,
) -> Result<()> {
    let req = QuoteRequest {
        source_currency: source.to_uppercase(),
        target_currency: target.to_uppercase(),
        source_amount: if is_target_amount { None } else { Some(amount) },
        target_amount: if is_target_amount { Some(amount) } else { None },
        profile: profile_id,
    };

    let quote: Quote = client
        .post(&format!("/v3/profiles/{profile_id}/quotes"), &req)
        .await?;

    println!("Quote ID:  {}", quote.id);
    println!("Rate:      {:.6}", quote.rate);
    println!("You send:  {:.2} {}", quote.source_amount, quote.source_currency);
    println!("They get:  {:.2} {}", quote.target_amount, quote.target_currency);
    println!("Fee:       {:.2} {}", quote.fee, quote.source_currency);
    println!("Status:    {}", quote.status);

    Ok(())
}

pub async fn transfer(
    client: &WiseClient,
    profile_id: u64,
    quote_id: &str,
    recipient_id: u64,
    reference: Option<String>,
) -> Result<()> {
    let req = TransferRequest {
        target_account: recipient_id,
        quote_uuid: quote_id.to_string(),
        customer_transaction_id: Uuid::new_v4().to_string(),
        details: reference.map(|r| TransferDetails {
            reference: Some(r),
        }),
    };

    let transfer: Transfer = client.post("/v1/transfers", &req).await?;

    println!("Transfer ID: {}", transfer.id);
    println!("Status:      {}", transfer.status);
    println!(
        "Amount:      {:.2} {} → {:.2} {}",
        transfer.source_value,
        transfer.source_currency,
        transfer.target_value,
        transfer.target_currency,
    );
    println!("Rate:        {:.6}", transfer.rate);
    println!();
    println!(
        "⚠ Transfer created but not funded. Fund from balance:\n  \
         POST /v3/profiles/{profile_id}/transfers/{}/payments\n  \
         {{\"type\": \"BALANCE\"}}",
        transfer.id
    );

    Ok(())
}

pub async fn transfers(client: &WiseClient, profile_id: u64, limit: u32) -> Result<()> {
    let since = (Utc::now() - chrono::Duration::days(90)).format("%Y-%m-%d");
    let transfers: Vec<Transfer> = client
        .get(&format!(
            "/v1/transfers?profile={profile_id}&limit={limit}&offset=0&createdDateStart={since}"
        ))
        .await?;

    #[derive(Tabled)]
    struct Row {
        id: u64,
        status: String,
        amount: String,
        rate: String,
        created: String,
        reference: String,
    }

    let rows: Vec<Row> = transfers
        .iter()
        .rev()
        .map(|t| Row {
            id: t.id,
            status: t.status.clone(),
            amount: format!(
                "{:.2} {} → {:.2} {}",
                t.source_value, t.source_currency, t.target_value, t.target_currency
            ),
            rate: format!("{:.4}", t.rate),
            created: t.created.get(..10).unwrap_or(&t.created).to_string(),
            reference: t.reference.clone().unwrap_or_default(),
        })
        .collect();

    println!("{}", Table::new(rows));
    Ok(())
}
