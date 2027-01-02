import { expect, test, type Page } from '@playwright/test';

import { login } from './support/auth';

const MOBILE_VIEWPORT = { width: 375, height: 812 };

async function expectNoHorizontalOverflow(page: Page) {
    const { scrollWidth, clientWidth } = await page.evaluate(() => ({
        scrollWidth: document.documentElement.scrollWidth,
        clientWidth: document.documentElement.clientWidth,
    }));

    expect(scrollWidth).toBeLessThanOrEqual(clientWidth);
}

test('keeps login, dashboard, procurement list, and mobile navigation usable on a phone viewport', async ({ page }) => {
    await page.setViewportSize(MOBILE_VIEWPORT);

    await test.step('renders the login form without horizontal overflow', async () => {
        await page.goto('/login');
        await expect(page.getByRole('heading', { name: 'Log in to your account' })).toBeVisible();
        await expect(page.getByLabel('Email address')).toBeVisible();
        await expect(page.getByLabel('Password', { exact: true })).toBeVisible();
        await expect(page.getByRole('button', { name: 'Log in' })).toBeVisible();
        await expectNoHorizontalOverflow(page);
    });

    await test.step('renders the dashboard without horizontal overflow', async () => {
        await login(page, 'secretariat@example.com');
        await expect(page).toHaveURL(/\/bac-secretariat\/dashboard$/);
        await expect(page.getByRole('heading', { name: 'BAC Secretariat Dashboard' })).toBeVisible();
        await expect(page.getByRole('button', { name: 'Toggle Sidebar' })).toBeVisible();
        await expectNoHorizontalOverflow(page);
    });

    await test.step('opens the mobile sidebar and navigates to the procurement list', async () => {
        await page.getByRole('button', { name: 'Toggle Sidebar' }).click();

        const sidebar = page.getByRole('dialog', { name: 'Sidebar' });
        await expect(sidebar).toBeVisible();
        await expect(sidebar.getByRole('link', { name: 'Dashboard' })).toBeVisible();
        await expect(sidebar.getByRole('link', { name: 'Procurement List' })).toBeVisible();

        await sidebar.getByRole('link', { name: 'Procurement List' }).click();
        await expect(page).toHaveURL(/\/bac-secretariat\/procurements-list$/);
        await expect(page.getByRole('heading', { name: 'Procurement List' })).toBeVisible();
        await expect(page.getByRole('button', { name: 'New Procurement' })).toBeVisible();
        await expect(page.getByRole('searchbox', { name: 'Search procurements' })).toBeVisible();
        await expectNoHorizontalOverflow(page);
    });
});
