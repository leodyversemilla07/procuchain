import { expect, test, type Page } from '@playwright/test';

import { login } from './support/auth';

const PDF_FILENAME = 'procurement-initiation.pdf';
const PDF_BYTES = Buffer.from('%PDF-1.4\nProcuChain E2E test document\n%%EOF\n');

async function createProcurement(page: Page, title: string) {
    await page.goto('/bac-secretariat/procurement-initiation');
    await expect(page.getByRole('heading', { name: 'Procurement Initiation', exact: true })).toBeVisible();

    const year = await page.locator('#pr_year').inputValue();
    const prNumber = `PR-${year}-001-0001`;

    await page.locator('#pr_sequence1').fill('001');
    await page.locator('#pr_sequence2').fill('0001');
    await page.locator('#app_reference').fill('AIP-2026-001');
    await page.locator('#title').fill(title);
    await page.locator('#abc_amount').fill('150000');

    await page.locator('#description').click();
    await page.getByRole('option', { name: 'Office Supplies and Materials', exact: true }).click();

    await page.locator('label[for="category-goods"]').click();
    await page.locator('label[for="funding-General Fund"]').click();
    await page.locator('label[for="mode-direct_acquisition"]').click();

    await page.locator('#office').click();
    await page.getByRole('option', { name: 'GSO - General Services Office', exact: true }).click();

    await expect(page.locator('#prepared_by')).not.toHaveValue('');
    const submit = page.getByRole('button', { name: 'Create Procurement' });
    await expect(submit).toBeEnabled();
    await submit.click();

    await expect(page).toHaveURL(/\/bac-secretariat\/procurements-list$/);
    const row = page.getByRole('row').filter({ has: page.getByRole('link', { name: title }) });
    await expect(row).toBeVisible();
    await expect(row.getByText(prNumber, { exact: true }).first()).toBeVisible();

    return prNumber;
}

test('creates a procurement, uploads a document, and verifies its integrity', async ({ page }) => {
    const title = 'E2E Office Supplies Procurement';

    await login(page, 'secretariat@example.com');
    await expect(page).toHaveURL(/\/bac-secretariat\/dashboard$/);

    let prNumber = '';

    await test.step('creates a procurement from the initiation form', async () => {
        prNumber = await createProcurement(page, title);
    });

    await test.step('uploads the procurement initiation document', async () => {
        await page.goto(`/bac-secretariat/procurement/${prNumber}/procurement_initiation`);
        await expect(page.getByRole('heading', { name: 'Procurement Initiation', exact: true })).toBeVisible();

        await page.locator('#file-procurement_initiation_document').setInputFiles({
            name: PDF_FILENAME,
            mimeType: 'application/pdf',
            buffer: PDF_BYTES,
        });
        await page.getByRole('button', { name: 'UPLOAD', exact: true }).click();

        const dialog = page.getByRole('alertdialog');
        await expect(dialog.getByText('Confirm Upload', { exact: true })).toBeVisible();
        await dialog.getByRole('button', { name: 'Confirm', exact: true }).click();

        await expect(page.getByText(PDF_FILENAME, { exact: true })).toBeVisible();
        await expect(page.getByText('Published', { exact: true })).toBeVisible();
        await expect(page.getByText('UPLOADED', { exact: true })).toBeVisible();
    });

    await test.step('verifies document integrity on the verification report', async () => {
        await page.goto(`/procurement/${prNumber}/verification`);
        await expect(page.getByRole('heading', { name: 'Verification Report' })).toBeVisible();
        await expect(page.getByText('Verification Successful', { exact: true })).toBeVisible();
        await expect(page.getByText('Hashes match', { exact: true })).toBeVisible();
        await expect(page.getByText('Verified', { exact: true }).first()).toBeVisible();
    });
});
