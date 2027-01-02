import { expect, test, type Locator, type Page } from '@playwright/test';

import { confirmPassword, login } from './support/auth';

async function dialogMetrics(dialog: Locator) {
    return dialog.evaluate((element) => {
        const rect = element.getBoundingClientRect();

        return {
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
            left: rect.left,
            viewportWidth: window.innerWidth,
            viewportHeight: window.innerHeight,
            clientHeight: element.clientHeight,
            scrollHeight: element.scrollHeight,
            overflowY: window.getComputedStyle(element).overflowY,
        };
    });
}

async function openSetupDialog(page: Page) {
    await login(page, 'hope@example.com');
    await expect(page).toHaveURL(/\/hope\/dashboard$/);

    await page.goto('/settings/two-factor');
    await expect(page).toHaveURL(/\/user\/confirm-password$/);
    await confirmPassword(page);
    await expect(page).toHaveURL(/\/settings\/two-factor$/);

    await page.getByRole('button', { name: 'Enable 2FA' }).click();

    const dialog = page.getByRole('dialog');
    await expect(dialog).toBeVisible();
    await expect(dialog.locator('#two-factor-setup-key')).toHaveValue(/^[A-Z2-7]{32}$/);
    await expect(dialog.getByAltText('Two-factor authentication QR code')).toBeVisible();

    return dialog;
}

test('keeps the two-factor setup dialog within the viewport and scrolls it on short screens', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 720 });
    const dialog = await openSetupDialog(page);

    await expect
        .poll(async () => {
            const metrics = await dialogMetrics(dialog);
            return metrics.top >= 0 && metrics.bottom <= metrics.viewportHeight;
        })
        .toBe(true);

    const setupKey = dialog.locator('#two-factor-setup-key');
    await expect(setupKey).toBeInViewport();

    await page.setViewportSize({ width: 1280, height: 600 });

    await expect
        .poll(async () => {
            const metrics = await dialogMetrics(dialog);
            return (
                metrics.top >= 0 &&
                metrics.bottom <= metrics.viewportHeight &&
                metrics.left >= 0 &&
                metrics.right <= metrics.viewportWidth &&
                metrics.overflowY === 'auto' &&
                metrics.scrollHeight > metrics.clientHeight
            );
        })
        .toBe(true);

    await setupKey.scrollIntoViewIfNeeded();
    await expect(setupKey).toBeInViewport();

    const scrolled = await dialog.evaluate((element) => {
        element.scrollTop = element.scrollHeight;
        return {
            scrollTop: element.scrollTop,
            maxScroll: element.scrollHeight - element.clientHeight,
        };
    });
    expect(scrolled.scrollTop).toBeGreaterThan(0);
    expect(scrolled.scrollTop).toBeCloseTo(scrolled.maxScroll, 0);
});
