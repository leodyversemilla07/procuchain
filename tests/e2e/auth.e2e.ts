import { expect, test, type Page } from '@playwright/test';

async function submitLogin(page: Page, email: string, password: string) {
    await page.getByLabel('Email address').fill(email);
    await page.getByLabel('Password', { exact: true }).fill(password);

    const response = page.waitForResponse(
        (candidate) => candidate.request().method() === 'POST' && new URL(candidate.url()).pathname === '/login',
    );
    await page.getByRole('button', { name: 'Log in' }).click();
    await response;
}

test('rejects invalid credentials and locks the account after three failed attempts', async ({ page }) => {
    await page.goto('/login');

    for (let attempt = 1; attempt <= 3; attempt++) {
        await test.step(`rejects failed login attempt ${attempt}`, async () => {
            await submitLogin(page, 'chairman@example.com', 'incorrect-password');
            await expect(page.getByText('These credentials do not match our records.')).toBeVisible();
            await expect(page).toHaveURL(/\/login$/);
        });
    }

    await test.step('blocks the correct password while the account is locked', async () => {
        await submitLogin(page, 'chairman@example.com', 'password');
        await expect(
            page.getByText('This account is temporarily locked. Try again after the lock period expires.'),
        ).toBeVisible();
        await expect(page).toHaveURL(/\/login$/);
    });
});
