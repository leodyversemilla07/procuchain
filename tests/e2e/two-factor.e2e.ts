import { expect, test } from '@playwright/test';

import { confirmPassword, login, logout } from './support/auth';
import { totp } from './support/totp';

test('completes two-factor authentication login with TOTP and recovery codes', async ({ page }) => {
    await test.step('logs in and confirms the password before managing two-factor authentication', async () => {
        await login(page, 'test@example.com');
        await expect(page).toHaveURL(/\/admin\/dashboard$/);

        await page.goto('/settings/two-factor');
        await expect(page).toHaveURL(/\/user\/confirm-password$/);
        await confirmPassword(page);

        await expect(page).toHaveURL(/\/settings\/two-factor$/);
        await expect(page.getByText('Disabled', { exact: true })).toBeVisible();
    });

    let secret: string;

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

    let recoveryCodes: string[];

    await test.step('displays recovery codes after two-factor authentication is enabled', async () => {
        await page.getByRole('button', { name: /View Recovery Codes/ }).click();

        const codes = page.getByRole('list', { name: 'Recovery codes' }).getByRole('listitem');
        await expect(codes).toHaveCount(8);
        recoveryCodes = (await codes.allTextContents()).map((code) => code.trim());
        expect(recoveryCodes[0]).toMatch(/^[a-z0-9]{5}-[a-z0-9]{5}$/);
    });

    await test.step('requires a TOTP code when logging in again', async () => {
        await logout(page, 'Test Admin');
        await login(page, 'test@example.com');

        await expect(page).toHaveURL(/\/two-factor-challenge$/);
        await expect(page.getByRole('heading', { name: 'Two-Factor Authentication' })).toBeVisible();

        await page.locator('#code').fill(totp(secret, 1));
        await page.getByRole('button', { name: 'Verify' }).click();

        await expect(page).toHaveURL(/\/admin\/dashboard$/);
    });

    await test.step('accepts a recovery code when logging in again', async () => {
        await logout(page, 'Test Admin');
        await login(page, 'test@example.com');

        await expect(page).toHaveURL(/\/two-factor-challenge$/);
        await page.getByRole('tab', { name: 'Recovery Code' }).click();
        await page.locator('#recovery_code').fill(recoveryCodes[0]);
        await page.getByRole('button', { name: 'Verify' }).click();

        await expect(page).toHaveURL(/\/admin\/dashboard$/);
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
