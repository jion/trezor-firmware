use crate::{
    definitions,
    helpers::{Refund, Trade, address_from_bytes, format_ethereum_amount, is_swap},
    paths::Bip32Path,
    payment_request::parse_amount,
    proto::{
        common::{PaymentRequest, button_request::ButtonRequestType},
        definitions::{NetworkInfo, TokenInfo},
    },
    sc_constants::{SC_FUNC_APPROVE_REVOKE_AMOUNT, get_approve_known_address},
    strutil::hex_encode,
    tokens, uformat,
};
#[cfg(not(test))]
use alloc::{
    vec::Vec,
};
use primitive_types::U256;
#[cfg(test)]
use std::{
    vec::Vec,
};
use trezor_app_sdk::{
    Error, Result,
    ui::{self, Property, StrExt},
    unwrap,
};

// TODO: This threshold is arbitrary
const LONG_MSG_PAGE_THRESHOLD: usize = 300;

pub(crate) fn require_confirm_approve<'a>(
    to_bytes: &'a [u8],
    value: Option<U256>,
    dp: &'a Bip32Path,
    maximum_fee: &'a str,
    fee_info_items: &[Property<'a>],
    chain_id: u64,
    network: &'a NetworkInfo,
    token: &'a TokenInfo,
    token_address: &'a [u8],
    chunkify: bool,
) -> Result<()> {
    let recipient_str = get_approve_known_address(to_bytes);
    let recipient_addr = address_from_bytes(to_bytes, Some(network));
    let chain_id_str = uformat!("{} (0x{:x})", chain_id, chain_id);
    let token_address_str = address_from_bytes(token_address, Some(network));
    let total_amount = if let Some(value) = value {
        Some(format_ethereum_amount(value, Some(token), network, false))
    } else {
        None
    };
    let (_, account_path) = dp.account_and_path();

    let is_unknown_token = token == &tokens::unknown_token();
    let is_unknown_network = network == &definitions::unknown_network();

    confirm_ethereum_approve(
        &recipient_addr,
        recipient_str,
        is_unknown_token,
        &token_address_str,
        &token.symbol,
        is_unknown_network,
        &chain_id_str,
        &network.name,
        value == Some(U256::from(SC_FUNC_APPROVE_REVOKE_AMOUNT)),
        total_amount.as_deref(),
        account_path.as_deref(),
        maximum_fee,
        fee_info_items,
        chunkify,
    )?;
    Ok(())
}

fn confirm_ethereum_approve<'a>(
    recipient_addr: &'a str,
    recipient_str: Option<&'a str>,
    is_unknown_token: bool,
    token_address: &'a str,
    token_symbol: &'a str,
    is_unknown_network: bool,
    chain_id: &'a str,
    network_name: &'a str,
    is_revoke: bool,
    total_amount: Option<&'a str>,
    account_path: Option<&'a str>,
    maximum_fee: &'a str,
    fee_info_items: &[Property<'a>],
    chunkify: bool,
) -> Result<()> {
    let br_name = "confirm_ethereum_approve";
    let br_code = ButtonRequestType::ButtonRequestOther.into();
    let (title, action) = if is_revoke {
        (
            "Token revocation",
            "Review details to revoke token approval.",
        )
    } else {
        (
            "Token approval",
            "Review details to approve token spending.",
        )
    };

    ui::error_if_not_confirmed(ui::confirm_action(
        title,
        action,
        false,
        Some("Continue"),
        Some(br_name),
        ButtonRequestType::ButtonRequestOther.into(),
    )?)?;

    let subtitle = if is_revoke {
        "Revoke from"
    } else {
        "Approve to"
    };

    if let Some(recipient_str) = recipient_str {
        ui::interact_with_info_flow(
            |name| {
                ui::confirm_with_info(
                    title,
                    Some(subtitle),
                    &[StrExt::new(recipient_str, true)],
                    "Continue",
                    "Provider contract address",
                    name,
                    br_code,
                )
            },
            |name| {
                ui::show_info_with_cancel(
                    title,
                    &[Property::new("", recipient_addr, true)],
                    chunkify,
                    name,
                    br_code,
                )
            },
            br_name,
            None,
            None,
        )?;
    } else {
        ui::error_if_not_confirmed(ui::confirm_value(
            title,
            recipient_addr,
            None,
            Some(br_name),
            br_code,
            true,
            Some("Continue"),
            Some(subtitle),
            false,
            false,
            chunkify,
            false,
            true,
            false,
            None,
        )?)?;
    };

    if total_amount.is_none() {
        let content = uformat!("Approving unlimited amount of {}", token_symbol);
        ui::show_warning(
            "Important",
            &content,
            "Continue anyway",
            Some(br_name),
            ButtonRequestType::ButtonRequestWarning.into(),
            true,
            true,
        )?;
    }

    if is_unknown_token {
        ui::error_if_not_confirmed(ui::confirm_value(
            "Send",
            token_address,
            None,
            Some(br_name),
            ButtonRequestType::ButtonRequestOther.into(),
            true,
            None,
            Some("Token contract address"),
            false,
            false,
            chunkify,
            false,
            true,
            false,
            None,
        )?)?;
    }

    if is_unknown_network {
        ui::error_if_not_confirmed(ui::confirm_value(
            title,
            chain_id,
            Some("Chain ID"),
            Some(br_name),
            ButtonRequestType::ButtonRequestOther.into(),
            true,
            None,
            None,
            false,
            false,
            false,
            false,
            true,
            false,
            None,
        )?)?;
    }

    let mut props = Vec::with_capacity(2);
    if is_revoke {
        props.push(Property::new("Token", token_symbol, true));
    } else {
        props.push(Property::new(
            "Amount allowance",
            total_amount.unwrap_or("Unlimited"),
            false,
        ));
    }
    if !is_unknown_network {
        props.push(Property::new("Chain", network_name, false));
    }

    ui::error_if_not_confirmed(ui::confirm_properties(
        title,
        &props,
        None,
        Some("Continue"),
        false,
        Some(br_name),
        ButtonRequestType::ButtonRequestOther.into(),
    )?)?;

    let account_item = account_path.map(|p| [Property::new("Derivation path", p, true)]);

    ui::error_if_not_confirmed(ui::confirm_summary(
        Some(title),
        None,
        None,
        maximum_fee,
        tr!("send__maximum_fee"),
        None,
        account_item.as_ref().map(|a| a.as_slice()),
        Some("Fee info"),
        Some(fee_info_items),
        false,
        Some("confirm_total"),
        ButtonRequestType::ButtonRequestOther.into(),
    )?)?;

    Ok(())
}

pub(crate) fn require_confirm_tx<'a>(
    recipient: Option<&'a str>,
    value: U256,
    dp: &'a Bip32Path,
    maximum_fee: &'a str,
    fee_info_items: &'a [Property<'a>],
    network: &'a NetworkInfo,
    token: Option<&'a TokenInfo>,
    is_send: bool,
    chunkify: bool,
) -> Result<()> {
    let total_amount = format_ethereum_amount(value, token, network, false);
    let (account, account_path) = dp.account_and_path();

    confirm_ethereum_tx(
        recipient,
        &total_amount,
        account.as_deref(),
        account_path.as_deref(),
        maximum_fee,
        fee_info_items,
        is_send,
        None,
        None,
        chunkify,
    )?;
    Ok(())
}

fn confirm_ethereum_tx<'a>(
    recipient: Option<&'a str>,
    total_amount: &str,
    account: Option<&'a str>,
    account_path: Option<&'a str>,
    maximum_fee: &str,
    fee_info_items: &[Property<'a>],
    is_send: bool,
    br_name: Option<&'a str>,
    br_code: Option<i32>,
    chunkify: bool,
) -> Result<()> {
    let br_name = br_name.unwrap_or("confirm_total");
    let br_code = br_code.unwrap_or(ButtonRequestType::ButtonRequestSignTx.into());

    let subtitle = if !is_send && recipient.is_none() {
        None
    } else if is_send {
        Some("Recipient")
    } else {
        Some("Interaction contract address")
    };
    let title = "Send";

    let account_properties = get_account_info_items(account, account_path);
    let menu_items = &[ui::Details::new(
        "Account info",
        &account_properties,
        None,
        Some("Send from"),
        ButtonRequestType::ButtonRequestOther.into(),
    )];

    let menu = ui::Menu::new(menu_items, Some(ui::Cancel::new("Cancel sign")));

    let steps: [&dyn Fn() -> ui::UiResult; 2] = [
        &|| {
            ui::interact_with_menu_flow(
                |name| {
                    ui::confirm_value(
                        title,
                        recipient.unwrap_or("New contract will be deployed"),
                        None,
                        name,
                        br_code,
                        recipient.is_some(),
                        Some("Continue"),
                        subtitle,
                        false,
                        false,
                        if recipient.is_some() { chunkify } else { false },
                        false,
                        false,
                        true,
                        None,
                    )
                },
                &menu,
                Some("confirm_output"),
            )
        },
        &|| {
            ui::confirm_summary(
                Some(title),
                Some(total_amount),
                Some("Amount"),
                maximum_fee,
                tr!("send__maximum_fee"),
                None,
                None,
                Some("Fee info"),
                Some(fee_info_items),
                true,
                Some(br_name),
                br_code,
            )
        },
    ];

    ui::error_if_not_confirmed(ui::confirm_linear_flow(&steps)?)?;

    Ok(())
}

pub(crate) fn require_confirm_payment_request<'a>(
    provider_address: &'a str,
    verified_payment_req: &'a PaymentRequest,
    dp: &'a Bip32Path,
    maximum_fee: &'a str,
    fee_info_items: &'a [Property<'a>],
    chain_id: u64,
    network: &'a NetworkInfo,
    token: Option<&'a TokenInfo>,
    token_address: &'a str,
) -> Result<()> {
    let total_amount = format_ethereum_amount(
        parse_amount(unwrap!(verified_payment_req.amount.as_deref()))?,
        token,
        network,
        false,
    );

    let mut texts = Vec::new();
    let mut refunds = Vec::new();
    let mut trades = Vec::new();

    for memo in &verified_payment_req.memos {
        if let Some(text_memo) = &memo.text_memo {
            texts.push((None, text_memo.text.as_str()));
        } else if let Some(text_details_memo) = &memo.text_details_memo {
            texts.push((
                Some(text_details_memo.title.as_str()),
                text_details_memo.text.as_str(),
            ));
        } else if let Some(refund_memo) = &memo.refund_memo {
            let (refund_account, refund_account_path) = dp.account_and_path();
            refunds.push(Refund::new(
                &refund_memo.address,
                refund_account.as_deref(),
                refund_account_path.as_deref(),
            )?);
        } else if let Some(coin_purchase_memo) = &memo.coin_purchase_memo {
            let (coin_purchase_account, coin_purchase_account_path) = dp.account_and_path();
            trades.push(Trade::new(
                Some(&uformat!("- {}", total_amount.as_str())),
                &uformat!("+ {}", coin_purchase_memo.amount.as_str()),
                &coin_purchase_memo.address,
                coin_purchase_account.as_deref(),
                coin_purchase_account_path.as_deref(),
            )?);
        } else {
            return Err(Error::DataError(
                "Unrecognized memo type in payment request.",
            ));
        }
    }

    let (account, account_path) = dp.account_and_path();
    let mut account_items = Vec::with_capacity(3);
    if let Some(ref account) = account {
        account_items.push(Property::new("Account", account.as_str(), true));
    }
    if let Some(ref account_path) = account_path {
        account_items.push(Property::new(
            "Derivation path",
            account_path.as_str(),
            true,
        ));
    }
    let chain_id_str = uformat!("{} ({})", network.name.as_str(), chain_id);
    if chain_id != 0 {
        account_items.push(Property::new("Chain ID", chain_id_str.as_str(), true));
    }

    confirm_payment_request(
        verified_payment_req.recipient_name.as_str(),
        Some(&provider_address),
        texts.as_slice(),
        &refunds,
        &trades,
        &account_items,
        Some(maximum_fee),
        Some(fee_info_items),
        Some(&[("Token contract".into(), token_address.into())]),
    )?;

    Ok(())
}

fn confirm_payment_request<'a>(
    recipient_name: &'a str,
    recipient_address: Option<&'a str>,
    texts: &[(Option<&'a str>, &'a str)],
    refunds: &[Refund],
    trades: &[Trade],
    account_items: &[Property<'a>],
    transaction_fee: Option<&'a str>,
    fee_info_items: Option<&[Property<'a>]>,
    extra_menu_items: Option<&[(&'a str, &'a str)]>,
) -> Result<()> {
    let (title, summary_title) = if is_swap(trades)? {
        ("Swap", "Swap")
    } else {
        ("Confirm", "Summary")
    };

    for (text_title, text) in texts {
        ui::error_if_not_confirmed(ui::confirm_value(
            text_title.unwrap_or(title),
            text,
            None,
            Some("confirm_payment_request"),
            ButtonRequestType::ButtonRequestOther.into(),
            true,
            Some("Confirm"),
            None,
            false,
            false,
            false,
            false,
            false,
            false,
            None,
        )?)?;
    }

    let mut menu_items = Vec::new();

    let props;
    if let Some(recipient_address) = recipient_address {
        props = [Property::new("", recipient_address, true)];
        menu_items.push(ui::Details::new(
            "Provider address",
            &props,
            None,
            None,
            ButtonRequestType::ButtonRequestOther.into(),
        ));
    }

    let mut refund_account_infos: Vec<Vec<Property>> = Vec::with_capacity(refunds.len());
    for refund in refunds {
        let mut refund_account_info = Vec::with_capacity(3);
        refund_account_info.push(Property::new("", refund.address.as_str(), false));

        if let Some(ref refund_account) = refund.account {
            refund_account_info.push(Property::new("Account", refund_account.as_str(), true));
        }

        if let Some(ref refund_account_path) = refund.account_path {
            refund_account_info.push(Property::new(
                "Derivation path",
                refund_account_path.as_str(),
                true,
            ));
        }

        refund_account_infos.push(refund_account_info);
    }

    for refund_account_info in &refund_account_infos {
        menu_items.push(ui::Details::new(
            "Refund address",
            refund_account_info.as_slice(),
            None,
            None,
            ButtonRequestType::ButtonRequestOther.into(),
        ));
    }

    let menu = ui::Menu::new(menu_items.as_slice(), Some(ui::Cancel::new("Cancel sign")));

    let mut back_from_confirm_trade;
    loop {
        // back_from_confirm_trade = false;
        ui::error_if_not_confirmed(ui::interact_with_menu_flow(
            |name| {
                ui::confirm_value(
                    title,
                    recipient_name,
                    None,
                    name,
                    ButtonRequestType::ButtonRequestOther.into(),
                    true,
                    Some("Continue"),
                    Some("Provider"),
                    false,
                    false,
                    false,
                    false,
                    false,
                    true,
                    None,
                )
            },
            &menu,
            Some("confirm_payment_request"),
        )?)?;

        loop {
            back_from_confirm_trade = false;

            // HACK: if we have multiple trades to confirm, we disable the back button
            // to simplify the mechanism we use here to handle it.
            // In practice, this should never happen, since normally there is only one trade in a transaction,
            // but in theory it can (since SLIP-24 supports multiple CoinPurchaseMemos...)
            let can_go_back_from_trade = trades.len() == 1;

            for trade in trades {
                if matches!(
                    trade_flow(
                        title,
                        "Assets",
                        trade,
                        extra_menu_items,
                        can_go_back_from_trade,
                    )?,
                    ui::TrezorUiResult::Back
                ) {
                    back_from_confirm_trade = true;
                    break;
                }
            }

            if back_from_confirm_trade {
                break;
            }

            if let Some(transaction_fee) = transaction_fee {
                if matches!(
                    ui::confirm_summary(
                        Some(summary_title),
                        None,
                        None,
                        transaction_fee,
                        "Transaction fee",
                        None,
                        Some(account_items),
                        Some("Fee info"),
                        fee_info_items,
                        true,
                        Some("confirm_payment_request"),
                        ButtonRequestType::ButtonRequestSignTx.into(),
                    )?,
                    ui::TrezorUiResult::Back
                ) {
                    continue;
                } else {
                    break;
                }
            } else {
                break;
            }
        }
        if back_from_confirm_trade {
            continue;
        } else {
            break;
        }
    }

    Ok(())
}

fn get_account_info_items<'a>(
    account: Option<&'a str>,
    account_path: Option<&'a str>,
) -> Vec<Property<'a>> {
    let mut items = Vec::with_capacity(2);
    account.map(|acc| items.push(Property::new("Account", acc, false)));
    account_path.map(|path| items.push(Property::new("Derivation path", path, false)));

    items
}

pub(crate) fn require_confirm_address(
    address_bytes: &[u8],
    title: Option<&'static str>,
    subtitle: Option<&'static str>,
    description: Option<&'static str>,
    verb: Option<&'static str>,
    br_name: Option<&'static str>,
    warning_footer: Option<&'static str>,
) -> Result<()> {
    let address_hex = uformat!("0x{}", hex_encode(address_bytes).as_str());
    return confirm_address(
        title.unwrap_or("Signing address"),
        &address_hex,
        subtitle,
        description,
        verb,
        warning_footer,
        None,
        br_name,
        ButtonRequestType::ButtonRequestSignTx.into(),
    );
}

fn confirm_address(
    title: &str,
    address: &str,
    subtitle: Option<&str>,
    description: Option<&str>,
    verb: Option<&str>,
    warning_footer: Option<&str>,
    chunkify: Option<bool>,
    br_name: Option<&str>,
    br_code: i32,
) -> Result<()> {
    if matches!(
        ui::confirm_value(
            title,
            address,
            description,
            Some(br_name.unwrap_or("confirm_address")),
            br_code,
            true,
            verb,
            subtitle,
            false,
            false,
            chunkify.unwrap_or(true),
            false,
            true,
            false,
            warning_footer,
        ),
        Ok(ui::TrezorUiResult::Confirmed)
    ) {
        Ok(())
    } else {
        Err(Error::Cancelled)
    }
}

pub(crate) fn confirm_signverify(
    message: &str,
    address: &str,
    verify: bool,
    path: Option<&str>,
    account: Option<&str>,
    chunkify: bool,
) -> Result<()> {
    let (address_title, br_name) = if verify {
        ("Verify address", "verify_message")
    } else {
        ("Signing address", "sign_message")
    };

    let mut items = Vec::with_capacity(3);
    account.map(|a| items.push(Property::new("Account", a, true)));
    path.map(|p| items.push(Property::new("Derivation path", p, true)));
    let size = uformat!("{} bytes", message.len());
    items.push(Property::new("Message size", size.as_str(), true));

    loop {
        let res = ui::interact_with_info_flow(
            |name| {
                ui::confirm_value(
                    address_title,
                    address,
                    None,
                    name,
                    ButtonRequestType::ButtonRequestOther.into(),
                    true,
                    Some("Continue"),
                    None,
                    true,
                    false,
                    chunkify,
                    false,
                    true,
                    false,
                    None,
                )
            },
            |name| {
                ui::show_info_with_cancel(
                    "Information",
                    &items,
                    chunkify,
                    name,
                    ButtonRequestType::ButtonRequestOther.into(),
                )
            },
            br_name,
            None,
            None,
        );

        match res {
            Ok(_) => {
                break;
            }
            Err(_) => {
                // Right button aborts action, left goes back to showing address.
                if matches!(
                    ui::show_mismatch(
                        "Address mismatch?",
                        ButtonRequestType::ButtonRequestOther.into()
                    ),
                    Ok(ui::TrezorUiResult::Confirmed)
                ) {
                    return Err(Error::Cancelled);
                } else {
                    continue;
                }
            }
        }
    }

    let title = "Confirm message";
    let br_code = ButtonRequestType::ButtonRequestOther.into();
    let hold = !verify;
    if message.chars().count() > LONG_MSG_PAGE_THRESHOLD {
        ui::confirm_blob(
            title,
            message,
            None,
            None,
            br_name,
            br_code,
            hold,
            Some("Confirm"),
            None,
            chunkify,
            true,
            true,
        )?;
    } else {
        ui::error_if_not_confirmed(ui::confirm_value(
            title,
            message,
            None,
            Some(br_name),
            br_code,
            true,
            None,
            None,
            false,
            hold,
            false,
            false,
            true,
            false,
            None,
        )?)?;
    };
    Ok(())
}

pub(crate) fn require_confirm_claim<'a>(
    address_bytes: &'a [u8],
    dp: &'a Bip32Path,
    maximum_fee: &'a str,
    fee_info_items: &'a [Property<'a>],
    network: &'a NetworkInfo,
) -> Result<()> {
    let addr_str = address_from_bytes(address_bytes, Some(network));
    let (account, account_path) = dp.account_and_path();

    confirm_ethereum_staking_tx(
        tr!("ethereum__staking_claim"),
        tr!("ethereum__staking_claim_intro"),
        tr!("ethereum__staking_claim"),
        "",
        account.as_deref(),
        account_path.as_deref(),
        maximum_fee,
        &addr_str,
        tr!("ethereum__staking_claim_address"),
        fee_info_items,
        None,
        None,
    )?;

    Ok(())
}

fn confirm_ethereum_staking_tx<'a>(
    title: &'a str,
    intro_question: &'a str,
    verb: &'a str,
    total_amount: &'a str,
    account: Option<&'a str>,
    account_path: Option<&'a str>,
    maximum_fee: &'a str,
    address: &'a str,
    address_title: &'a str,
    info_items: &[Property<'a>],
    br_name: Option<&'a str>,
    br_code: Option<i32>,
) -> Result<()> {
    assert!(
        verb == tr!("ethereum__staking_stake")
            || verb == tr!("ethereum__staking_unstake")
            || verb == tr!("ethereum__staking_claim")
    );

    let br_name = br_name.unwrap_or("confirm_ethereum_staking_tx");
    let br_code = br_code.unwrap_or(ButtonRequestType::ButtonRequestSignTx.into());

    let mut menu_items = Vec::with_capacity(2);
    let props = [Property::new("", address, true)];
    menu_items.push(ui::Details::new(
        address_title,
        &props,
        None,
        None,
        ButtonRequestType::ButtonRequestOther.into(),
    ));

    let account_properties = get_account_info_items(account, account_path);
    if !account_properties.is_empty() {
        menu_items.push(ui::Details::new(
            "Account info",
            &account_properties,
            None,
            Some("Send from"),
            ButtonRequestType::ButtonRequestOther.into(),
        ));
    };

    let amount_label = if verb == tr!("ethereum__staking_claim") {
        None
    } else {
        Some("Amount")
    };

    let menu = ui::Menu::new(menu_items.as_slice(), Some(ui::Cancel::new("Cancel sign")));

    let steps: [&dyn Fn() -> ui::UiResult; 2] = [
        &|| {
            ui::interact_with_menu_flow(
                |name| {
                    ui::confirm_value(
                        verb,
                        intro_question,
                        None,
                        name,
                        ButtonRequestType::ButtonRequestSignTx.into(),
                        false,
                        None,
                        None,
                        false,
                        false,
                        false,
                        false,
                        false,
                        true,
                        None,
                    )
                },
                &menu,
                Some(br_name),
            )
        },
        &|| {
            ui::confirm_summary(
                Some(title),
                Some(total_amount),
                amount_label,
                maximum_fee,
                tr!("send__maximum_fee"),
                None,
                None,
                Some("Fee info"),
                Some(info_items),
                true,
                Some("confirm_total"),
                br_code,
            )
        },
    ];
    ui::error_if_not_confirmed(ui::confirm_linear_flow(&steps)?)?;

    Ok(())
}

pub(crate) fn require_confirm_other_data(data: &[u8], data_total: u32) -> Result<()> {
    let description = uformat!("Size: {} bytes", data_total);
    let subtitle = uformat!("All input data ({} bytes)", data_total);
    let data_str = hex_encode(data);
    ui::error_if_not_confirmed(ui::confirm_blob(
        "Input data",
        &data_str,
        Some(&description),
        Some(&subtitle),
        "confirm_data",
        ButtonRequestType::ButtonRequestSignTx.into(),
        false,
        Some("Confirm"),
        Some("Cancel sign"),
        false,
        true,
        true,
    )?)?;
    Ok(())
}

pub(crate) fn require_confirm_stake<'a>(
    address_bytes: &[u8],
    value: U256,
    dp: &'a Bip32Path,
    maximum_fee: &'a str,
    fee_info_items: &'a [Property<'a>],
    network: &'a NetworkInfo,
) -> Result<()> {
    let address_str = address_from_bytes(address_bytes, Some(network));
    let total_amount = format_ethereum_amount(value, None, network, false);
    let (account, account_path) = dp.account_and_path();

    confirm_ethereum_staking_tx(
        tr!("ethereum__staking_stake"),
        tr!("ethereum__staking_stake_intro"),
        tr!("ethereum__staking_stake"),
        &total_amount,
        account.as_deref(),
        account_path.as_deref(),
        maximum_fee,
        &address_str,
        tr!("ethereum__staking_stake_address"),
        fee_info_items,
        None,
        None,
    )?;

    Ok(())
}

pub(crate) fn require_confirm_unstake<'a>(
    address_bytes: &'a [u8],
    value: U256,
    dp: &'a Bip32Path,
    maximum_fee: &'a str,
    fee_info_items: &'a [Property<'a>],
    network: &'a NetworkInfo,
) -> Result<()> {
    let address_str = address_from_bytes(address_bytes, Some(network));
    let total_amount = format_ethereum_amount(value, None, network, false);
    let (account, account_path) = dp.account_and_path();

    confirm_ethereum_staking_tx(
        tr!("ethereum__staking_unstake"),
        tr!("ethereum__staking_unstake_intro"),
        tr!("ethereum__staking_unstake"),
        &total_amount,
        account.as_deref(),
        account_path.as_deref(),
        maximum_fee,
        &address_str,
        tr!("ethereum__staking_stake_address"),
        fee_info_items,
        None,
        None,
    )?;

    Ok(())
}

fn trade_flow(
    title: &str,
    subtitle: &str,
    trade: &Trade,
    extra_menu_items: Option<&[(&str, &str)]>,
    back_button: bool,
) -> ui::UiResult {
    let mut account_properties = Vec::with_capacity(3);
    account_properties.push(Property::new("", trade.address.as_str(), true));
    if let Some(ref account) = trade.account {
        account_properties.push(Property::new("Account", account.as_str(), true));
    }
    if let Some(ref account_path) = trade.account_path {
        account_properties.push(Property::new(
            "Derivation path",
            account_path.as_str(),
            true,
        ));
    }

    let mut menu_items = Vec::new();
    menu_items.push(ui::Details::new(
        "Receive address",
        &account_properties,
        None,
        Some("Send from"),
        ButtonRequestType::ButtonRequestOther.into(),
    ));

    let extra_props: Option<Vec<[Property; 1]>> = extra_menu_items.map(|items| {
        items
            .iter()
            .map(|(_, value)| [Property::new(*value, "", false)])
            .collect()
    });

    if let (Some(extra_menu_items), Some(extra_props)) = (extra_menu_items, extra_props.as_ref()) {
        for ((label, _), props) in extra_menu_items.iter().zip(extra_props.iter()) {
            menu_items.push(ui::Details::new(
                label,
                props,
                None,
                None,
                ButtonRequestType::ButtonRequestOther.into(),
            ));
        }
    }

    let menu = ui::Menu::new(&menu_items, Some(ui::Cancel::new("Cancel sign")));

    ui::interact_with_menu_flow(
        |name| {
            ui::confirm_trade(
                title,
                subtitle,
                &trade.buy_amount,
                trade.sell_amount.as_deref(),
                back_button,
                name,
                ButtonRequestType::ButtonRequestOther.into(),
            )
        },
        &menu,
        Some("confirm_trade"),
    )
}
