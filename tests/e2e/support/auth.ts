import { expect, type Page } from '@playwright/test';

export const PASSWORD = 'password';

export async function login(page: Page, email: string, password = PASSWORD) {
    await page.goto('/login');
    await page.getByLabel('Email address').fill(email);
    await page.getByLabel('Password', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Log in' }).click();
}

export async function confirmPassword(page: Page, password = PASSWORD) {
    await expect(page).toHaveURL(/\/user\/confirm-password$/);
    await page.getByLabel('Password', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Confirm password' }).click();
}

export async function logout(page: Page, userName: string) {
    await page.getByRole('button', { name: new RegExp(userName) }).click();
    await page.getByRole('menuitem', { name: 'Log out' }).click();
    await expect(page).toHaveURL(/\/$/);
}
