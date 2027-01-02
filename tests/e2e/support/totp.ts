import { createHmac } from 'node:crypto';

const BASE32_ALPHABET = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';

function decodeBase32(secret: string): Buffer {
    const normalized = secret.toUpperCase().replace(/=+$/, '');
    const bytes: number[] = [];
    let buffer = 0;
    let bits = 0;

    for (const character of normalized) {
        const value = BASE32_ALPHABET.indexOf(character);
        if (value === -1) {
            throw new Error(`Invalid base32 character: ${character}`);
        }

        buffer = (buffer << 5) | value;
        bits += 5;

        if (bits >= 8) {
            bytes.push((buffer >>> (bits - 8)) & 0xff);
            bits -= 8;
        }
    }

    return Buffer.from(bytes);
}

export function totp(secret: string, stepOffset = 0): string {
    const step = Math.floor(Date.now() / 1000 / 30) + stepOffset;
    const counter = Buffer.alloc(8);
    counter.writeBigUInt64BE(BigInt(step));

    const digest = createHmac('sha1', decodeBase32(secret)).update(counter).digest();
    const offset = digest[digest.length - 1] & 0x0f;
    const code =
        ((digest[offset] & 0x7f) << 24) |
        ((digest[offset + 1] & 0xff) << 16) |
        ((digest[offset + 2] & 0xff) << 8) |
        (digest[offset + 3] & 0xff);

    return String(code % 1_000_000).padStart(6, '0');
}
