//! MCP handlers for the daily expense ledger and the audit log.

use crate::mcp::compact::{audit_compact, expense_compact, expense_totals_compact};
use crate::mcp::response::{Resp, arg_bool, arg_num, arg_present, arg_str};
use crate::mcp::schema::{EXPENSE_METHOD_ENUM, MAX_EXPENSE_ITEMS};
use subtrack_core::json::{number, quote_string as js_str};
use subtrack_db::db::{self, NewExpenseItem};

const MAX_AMOUNT: f64 = 99_999_999.0;
const MAX_CATEGORY: usize = 50;
const MAX_NOTE: usize = 500;
const GROUPS: [&str; 3] = ["category", "method", "day"];

fn arg_date(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
    key: &str,
) -> Result<Option<String>, String> {
    match arg_str(args, key) {
        Some(v) if subtrack_core::validation::is_valid_iso_date(v) => Ok(Some(v.to_string())),
        Some(v) => Err(format!("{} must be a valid YYYY-MM-DD date: {}", key, v)),
        None => Ok(None),
    }
}

/// Current calendar month as an inclusive `from`/`to` pair.
fn month_bounds(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Result<(String, String), String> {
    let from = arg_date(args, "from")?;
    let to = arg_date(args, "to")?;
    let (current_from, current_to) = subtrack_core::date::get_period_date_range("monthly");
    Ok((from.unwrap_or(current_from), to.unwrap_or(current_to)))
}

fn convert_amount(
    amount: f64,
    currency: &str,
    target: &str,
    rates: &subtrack_core::fx::FxRates,
) -> Result<f64, String> {
    subtrack_core::fx::try_convert(amount, currency, target, &rates.rates)
        .ok_or_else(|| format!("No FX rate for {} -> {}", currency, target))
}

pub(super) fn handle_list_expenses(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Resp {
    let (from, to, all) = if arg_bool(args, "all") == Some(true) {
        (None, None, true)
    } else if let Some(date) = match arg_date(args, "date") {
        Ok(date) => date,
        Err(e) => return Resp::err(e),
    } {
        (Some(date.clone()), Some(date), false)
    } else {
        match month_bounds(args) {
            Ok((from, to)) => (Some(from), Some(to), false),
            Err(e) => return Resp::err(e),
        }
    };

    match db::get_expenses(from.as_deref(), to.as_deref(), all) {
        Ok(days) => {
            let items: Vec<String> = days.iter().map(expense_compact).collect();
            Resp::ok(format!("[{}]", items.join(",")))
        }
        Err(e) => Resp::err(e.to_string()),
    }
}

pub(super) fn handle_get_expense_totals(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Resp {
    let (from, to) = match month_bounds(args) {
        Ok(bounds) => bounds,
        Err(e) => return Resp::err(e),
    };
    let group = arg_str(args, "group").unwrap_or("category");
    if !GROUPS.contains(&group) {
        return Resp::err(format!("group must be one of: {}", GROUPS.join(", ")));
    }
    let target = arg_str(args, "currency").map(|c| c.to_uppercase());
    if let Some(target) = &target
        && !subtrack_core::validation::is_valid_currency(target)
    {
        return Resp::err(format!("Invalid currency: {}", target));
    }

    let mut totals = match db::get_expense_totals(&from, &to) {
        Ok(v) => v,
        Err(e) => return Resp::err(e.to_string()),
    };
    let mut groups = match db::get_expense_groups(&from, &to, group) {
        Ok(v) => v,
        Err(e) => return Resp::err(e.to_string()),
    };

    if let Some(target) = &target {
        let rates = subtrack_core::fx::fetch_rates();
        for (currency, amount) in &mut totals {
            match convert_amount(*amount, currency, target, &rates) {
                Ok(converted) => *amount = converted,
                Err(e) => return Resp::err(e),
            }
        }
        for (_, currency, amount) in &mut groups {
            match convert_amount(*amount, currency, target, &rates) {
                Ok(converted) => *amount = converted,
                Err(e) => return Resp::err(e),
            }
        }
    }

    let currency_json = target
        .as_deref()
        .map(js_str)
        .unwrap_or_else(|| "null".to_string());
    let group_items: Vec<String> = groups
        .iter()
        .map(|(key, currency, amount)| {
            format!(
                "{{\"key\":{},\"currency\":{},\"amount\":{}}}",
                js_str(key),
                js_str(currency),
                number(*amount)
            )
        })
        .collect();
    let body = format!(
        "\"from\":{},\"to\":{},\"group\":{},\"currency\":{},\"totals\":{},\"groups\":[{}]",
        js_str(&from),
        js_str(&to),
        js_str(group),
        currency_json,
        expense_totals_compact(&totals),
        group_items.join(","),
    );
    Resp::ok(format!("{{{}}}", body))
}

fn parse_item(value: &serde_json::Value) -> Result<NewExpenseItem, String> {
    let obj = value
        .as_object()
        .ok_or_else(|| "each item must be an object".to_string())?;

    let amount = obj
        .get("amount")
        .and_then(serde_json::Value::as_f64)
        .ok_or_else(|| "item.amount must be a number".to_string())?;
    if !amount.is_finite() || amount <= 0.0 || amount > MAX_AMOUNT {
        return Err(format!(
            "item.amount must be greater than 0 and at most {}",
            number(MAX_AMOUNT)
        ));
    }

    let currency = obj
        .get("currency")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "item.currency must be a string".to_string())?
        .trim()
        .to_uppercase();
    if !subtrack_core::validation::is_valid_currency(&currency) {
        return Err(format!("Invalid item.currency: {}", currency));
    }

    let category = obj
        .get("category")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("other")
        .trim()
        .to_lowercase();
    if category.is_empty() || category.chars().count() > MAX_CATEGORY {
        return Err(format!(
            "item.category must be 1-{} characters",
            MAX_CATEGORY
        ));
    }

    let method = obj
        .get("method")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("other")
        .trim()
        .to_lowercase();
    if !EXPENSE_METHOD_ENUM.contains(&method.as_str()) {
        return Err(format!(
            "Invalid item.method: {} (choose from {})",
            method,
            EXPENSE_METHOD_ENUM.join(", ")
        ));
    }

    let note = match obj.get("note") {
        None | Some(serde_json::Value::Null) => None,
        Some(value) => {
            let note = value
                .as_str()
                .ok_or_else(|| "item.note must be a string".to_string())?
                .trim()
                .to_string();
            if note.chars().count() > MAX_NOTE {
                return Err(format!("item.note too long (max {} chars)", MAX_NOTE));
            }
            if note.is_empty() { None } else { Some(note) }
        }
    };

    Ok(NewExpenseItem {
        amount,
        currency,
        category,
        method,
        note,
    })
}

pub(super) fn handle_add_expense(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Resp {
    let date = match arg_date(args, "date") {
        Ok(date) => date.unwrap_or_else(subtrack_core::date::today_string),
        Err(e) => return Resp::err(e),
    };
    let raw_items = match args.and_then(|m| m.get("items")).and_then(|v| v.as_array()) {
        Some(items) => items,
        None => return Resp::err("items must be an array"),
    };
    if raw_items.is_empty() {
        return Resp::err("items must not be empty");
    }
    if raw_items.len() > MAX_EXPENSE_ITEMS {
        return Resp::err(format!("items too long (max {} items)", MAX_EXPENSE_ITEMS));
    }
    let mut items = Vec::with_capacity(raw_items.len());
    for raw in raw_items {
        match parse_item(raw) {
            Ok(item) => items.push(item),
            Err(e) => return Resp::err(e),
        }
    }
    let count = items.len();
    match db::append_expense_items(&date, &items) {
        Ok(()) => Resp::ok(format!(
            "{{\"success\":true,\"date\":{},\"items\":{}}}",
            js_str(&date),
            count
        )),
        Err(e) => Resp::err(e.to_string()),
    }
}

pub(super) fn handle_delete_expense(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Resp {
    let selector = arg_str(args, "selector").unwrap_or("").trim();
    if selector.is_empty() {
        return Resp::err("selector is required");
    }
    if arg_bool(args, "confirm") != Some(true) {
        return Resp::err("Deleting an expense requires confirm: true");
    }
    let item_id = if arg_present(args, "itemId") {
        let raw = arg_num(args, "itemId").unwrap_or(f64::NAN);
        if !raw.is_finite() || raw.fract() != 0.0 || raw < 1.0 {
            return Resp::err("itemId must be a positive integer");
        }
        Some(raw as i64)
    } else {
        None
    };

    let result = match item_id {
        Some(id) => db::delete_expense_item(selector, id),
        None => db::delete_expense_day(selector),
    };
    match result {
        Ok(true) => Resp::ok("{\"success\":true}"),
        Ok(false) => Resp::err("Expense not found"),
        Err(e) => Resp::err(e.to_string()),
    }
}

pub(super) fn handle_get_audit_logs(
    args: Option<&serde_json::Map<String, serde_json::Value>>,
) -> Resp {
    let from = match arg_date(args, "from") {
        Ok(v) => v,
        Err(e) => return Resp::err(e),
    };
    let to = match arg_date(args, "to") {
        Ok(v) => v,
        Err(e) => return Resp::err(e),
    };
    let target_id = if arg_present(args, "targetId") {
        let raw = arg_num(args, "targetId").unwrap_or(f64::NAN);
        if !raw.is_finite() || raw.fract() != 0.0 || raw < 1.0 {
            return Resp::err("targetId must be a positive integer");
        }
        Some(raw as i64)
    } else {
        None
    };
    let limit = arg_num(args, "limit").map(|n| n as i64).unwrap_or(50);
    let offset = arg_num(args, "offset").map(|n| n as i64).unwrap_or(0);

    let entries = db::get_audit_logs_filtered(
        arg_str(args, "action"),
        target_id,
        limit,
        offset,
        from.as_deref(),
        to.as_deref(),
    );
    let items: Vec<String> = entries.iter().map(audit_compact).collect();
    Resp::ok(format!("[{}]", items.join(",")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(value: serde_json::Value) -> Result<NewExpenseItem, String> {
        parse_item(&value)
    }

    #[test]
    fn item_normalizes_case_and_optional_note() {
        let parsed = item(serde_json::json!({
            "amount": 12.5,
            "currency": " jpy ",
            "category": " Food ",
            "method": "CARD",
            "note": "  lunch  "
        }))
        .unwrap();
        assert_eq!(parsed.amount, 12.5);
        assert_eq!(parsed.currency, "JPY");
        assert_eq!(parsed.category, "food");
        assert_eq!(parsed.method, "card");
        assert_eq!(parsed.note.as_deref(), Some("lunch"));
    }

    #[test]
    fn item_rejects_invalid_values() {
        assert!(item(serde_json::json!({ "amount": 0, "currency": "JPY" })).is_err());
        assert!(item(serde_json::json!({ "amount": 1, "currency": "XXX" })).is_err());
        assert!(
            item(serde_json::json!({
                "amount": 1, "currency": "JPY", "method": "crypto"
            }))
            .is_err()
        );
        assert!(
            item(serde_json::json!({
                "amount": 1, "currency": "JPY", "note": "x".repeat(MAX_NOTE + 1)
            }))
            .is_err()
        );
    }

    #[test]
    fn dates_are_validated_and_month_bounds_default() {
        let args = serde_json::json!({ "from": "2026-11-01", "to": "2026-11-30" });
        let args = args.as_object();
        assert_eq!(
            arg_date(args, "from").unwrap(),
            Some("2026-11-01".to_string())
        );
        assert!(arg_date(args, "to").unwrap().is_some());

        let bad = serde_json::json!({ "date": "11/23/2026" });
        assert!(arg_date(bad.as_object(), "date").is_err());

        let (from, to) = month_bounds(None).unwrap();
        assert!(subtrack_core::validation::is_valid_iso_date(&from));
        assert!(subtrack_core::validation::is_valid_iso_date(&to));
        assert!(from <= to);
    }
}
