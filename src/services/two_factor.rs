use hmac::{Hmac, Mac};
use laravel::prelude::Dates;
use qrcode::{QrCode, render::svg};
use sha1::Sha1;

use crate::models::User;

type HmacSha1 = Hmac<Sha1>;
const BASE32: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const TOTP_PERIOD_SECONDS: u64 = 30;

pub fn generate_secret() -> String {
    encode_base32(laravel::str::random(32).as_bytes())
}

pub fn generate_recovery_codes() -> Vec<String> {
    (0..8)
        .map(|_| {
            let code = laravel::str::random(10).to_ascii_lowercase();
            format!("{}-{}", &code[..5], &code[5..])
        })
        .collect()
}

pub fn provisioning_uri(user: &User, secret: &str) -> String {
    let issuer = percent_encode("ProcuChain");
    let account = percent_encode(&user.email);
    format!("otpauth://totp/{issuer}:{account}?secret={secret}&issuer={issuer}&algorithm=SHA1&digits=6&period=30")
}

pub fn qr_svg(uri: &str) -> laravel::Result<String> {
    let code = QrCode::new(uri.as_bytes()).map_err(|_| laravel::abort(500))?;
    Ok(code.render::<svg::Color>().min_dimensions(240, 240).build())
}

pub fn verify_code(secret: &str, code: &str) -> bool {
    let seconds = laravel::now().format("%s").parse::<u64>().unwrap_or_default();
    verify_code_at(secret, code, seconds)
}

pub fn verify_code_at(secret: &str, code: &str, seconds: u64) -> bool {
    if code.len() != 6 || !code.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    let Some(secret) = decode_base32(secret) else {
        return false;
    };
    verify_code_at_secret(&secret, code, seconds)
}

pub fn code_at(secret: &str, seconds: u64) -> Option<String> {
    let secret = decode_base32(secret)?;
    totp(&secret, seconds / TOTP_PERIOD_SECONDS)
}

fn verify_code_at_secret(secret: &[u8], code: &str, seconds: u64) -> bool {
    let current_step = seconds / TOTP_PERIOD_SECONDS;
    [-1_i64, 0, 1].into_iter().any(|offset| {
        let step = current_step as i64 + offset;
        step >= 0
            && totp(secret, step as u64)
                .is_some_and(|expected| constant_time_equal(expected.as_bytes(), code.as_bytes()))
    })
}

pub fn recovery_code_index(codes: &[String], submitted: &str) -> Option<usize> {
    let submitted = normalize_recovery_code(submitted);
    codes.iter().position(|code| normalize_recovery_code(code) == submitted)
}

fn totp(secret: &[u8], step: u64) -> Option<String> {
    let mut mac = HmacSha1::new_from_slice(secret).ok()?;
    mac.update(&step.to_be_bytes());
    let digest = mac.finalize().into_bytes();
    let offset = usize::from(digest[19] & 0x0f);
    let binary = (u32::from(digest[offset] & 0x7f) << 24)
        | (u32::from(digest[offset + 1]) << 16)
        | (u32::from(digest[offset + 2]) << 8)
        | u32::from(digest[offset + 3]);
    Some(format!("{:06}", binary % 1_000_000))
}

fn encode_base32(bytes: &[u8]) -> String {
    let mut result = String::new();
    let mut buffer = 0_u32;
    let mut bits = 0_u8;

    for byte in bytes {
        buffer = (buffer << 8) | u32::from(*byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            result.push(char::from(BASE32[((buffer >> bits) & 0x1f) as usize]));
        }
    }

    if bits > 0 {
        result.push(char::from(BASE32[((buffer << (5 - bits)) & 0x1f) as usize]));
    }
    result
}

fn decode_base32(value: &str) -> Option<Vec<u8>> {
    let mut result = Vec::new();
    let mut buffer = 0_u32;
    let mut bits = 0_u8;

    for byte in value.bytes().filter(|byte| *byte != b'=') {
        let value = BASE32
            .iter()
            .position(|candidate| candidate.eq_ignore_ascii_case(&byte))? as u32;
        buffer = (buffer << 5) | value;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            result.push(((buffer >> bits) & 0xff) as u8);
        }
    }

    (!result.is_empty()).then_some(result)
}

fn normalize_recovery_code(value: &str) -> String {
    value
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|character| character.to_ascii_lowercase())
        .collect()
}

fn constant_time_equal(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }

    left.iter()
        .zip(right)
        .fold(0_u8, |difference, (left, right)| difference | (left ^ right))
        == 0
}

fn percent_encode(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}
