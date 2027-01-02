import { expect, test, type Page } from '@playwright/test';

import { confirmPassword, login, logout } from './support/auth';
import { totp } from './support/totp';

async function expectAdminDashboard(page: Page) {
    await expect(page).toHaveURL(/\/admin\/dashboard$/);
    // The dashboard's deferred analytics request must finish before navigating away,
    // otherwise its session save can overwrite the intended URL set by the next page.
    await expect(page.getByRole('heading', { name: 'User Activity Analytics' })).toBeVisible();
}

test('completes two-factor authentication login with TOTP and recovery codes', async ({ page }) => {
    await test.step('logs in and confirms the password before managing two-factor authentication', async () => {
        await login(page, 'test@example.com');
        await expectAdminDashboard(page);

        await page.goto('/settings/two-factor');
        await expect(page).toHaveURL(/\/user\/confirm-password$/);
        await confirmPassword(page);

        await expect(page).toHaveURL(/\/settings\/two-factor$/);
        await expect(page.getByText('Disabled', { exact: true })).toBeVisible();
    });

    let secret = '';

    await test.step('enables two-factor authentication through the setup dialog', async () => {
        await page.getByRole('button', { name: 'Enable 2FA' }).click();

        const dialog = page.getByRole('dialog');
        await expect(dialog).toBeVisible();
        await expect(dialog.getByText('Enable Two-Factor Authentication', { exact: true })).toBeVisible();

        const setupKey = dialog.locator('#two-factor-setup-key');
        await expect(setupKey).toHaveValue(/^[A-Z2-7]{32}$/);
        secret = await setupKey.inputValue();
        await expect(dialog.getByAltText('Two-factor authentication QR code')).toBeVisible();

        await dialog.getByRole('button', { name: 'Continue' }).click();
        await expect(dialog.getByText('Verify Authentication Code', { exact: true })).toBeVisible();

        await dialog.locator('#otp').fill(totp(secret));
        await dialog.getByRole('button', { name: 'Confirm' }).click();

        await expect(dialog).toBeHidden();
        await expect(page.getByText('Enabled', { exact: true })).toBeVisible();
    });

    let recoveryCodes: string[] = [];

    await test.step('displays recovery codes after two-factor authentication is enabled', async () => {
        await page.getByRole('button', { name: /View Recovery Codes/ }).click();

        const codes = page.getByRole('list', { name: 'Recovery codes' }).getByRole('listitem');
        await expect(codes).toHaveCount(8);
        recoveryCodes = (await codes.allTextContents()).map((code) => code.trim());
        expect(recoveryCodes[0]).toMatch(/^[a-z0-9]{5}-[a-z0-9]{5}$/);
    });

    const invalidMessage = 'The provided two-factor authentication code was invalid.';
    const usedTotpCode = totp(secret, 1);
    const validTotpCodes = new Set([totp(secret, -1), totp(secret, 0), usedTotpCode]);
    let invalidTotpCode = '000000';
    while (validTotpCodes.has(invalidTotpCode)) {
        invalidTotpCode = String((Number(invalidTotpCode) + 1) % 1_000_000).padStart(6, '0');
    }

    await test.step('rejects an invalid TOTP code, then accepts a valid code', async () => {
        await logout(page, 'Test Admin');
        await login(page, 'test@example.com');

        await expect(page).toHaveURL(/\/two-factor-challenge$/);
        await expect(page.getByRole('heading', { name: 'Two-Factor Authentication' })).toBeVisible();

        await page.locator('#code').fill(invalidTotpCode);
        await page.getByRole('button', { name: 'Verify' }).click();
        await expect(page.getByText(invalidMessage)).toBeVisible();
        await expect(page).toHaveURL(/\/two-factor-challenge$/);

        await page.locator('#code').fill(usedTotpCode);
        await page.getByRole('button', { name: 'Verify' }).click();

        await expectAdminDashboard(page);
    });

    await test.step('rejects a replayed TOTP code and an invalid recovery code, then accepts a valid recovery code', async () => {
        await logout(page, 'Test Admin');
        await login(page, 'test@example.com');

        await expect(page).toHaveURL(/\/two-factor-challenge$/);
        await page.locator('#code').fill(usedTotpCode);
        await page.getByRole('button', { name: 'Verify' }).click();
        await expect(page.getByText(invalidMessage)).toBeVisible();
        await expect(page).toHaveURL(/\/two-factor-challenge$/);

        const invalidRecoveryCode = recoveryCodes.includes('00000-00000') ? '11111-11111' : '00000-00000';
        await page.getByRole('tab', { name: 'Recovery Code' }).click();
        await page.locator('#recovery_code').fill(invalidRecoveryCode);
        await page.getByRole('button', { name: 'Verify' }).click();
        await expect(page.getByText(invalidMessage)).toBeVisible();
        await expect(page).toHaveURL(/\/two-factor-challenge$/);

        await page.locator('#recovery_code').fill(recoveryCodes[0]);
        await page.getByRole('button', { name: 'Verify' }).click();
        await expectAdminDashboard(page);
    });

    await test.step('disables two-factor authentication after confirming the password again', async () => {
        await page.goto('/settings/two-factor');
        await confirmPassword(page);

        await expect(page).toHaveURL(/\/settings\/two-factor$/);
        await expect(page.getByText('Enabled', { exact: true })).toBeVisible();

        await page.getByRole('button', { name: 'Disable 2FA' }).click();
        await expect(page.getByText('Disabled', { exact: true })).toBeVisible();
    });
});
