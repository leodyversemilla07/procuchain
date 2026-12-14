import { createElement, type ComponentProps, type ReactNode } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it, vi } from 'vite-plus/test';
import ShowProcurement from '@/pages/procurements/show-procurement';

vi.mock('@/layouts/app-layout', () => ({ default: ({ children }: { children: ReactNode }) => children }));

vi.mock('@inertiajs/react', async (importOriginal) => ({
    ...(await importOriginal<typeof import('@inertiajs/react')>()),
    Head: () => null,
    usePage: () => ({ props: { auth: { role: 'admin' } } }),
    Link: ({ href, ...props }: { href: string }) => createElement('a', { ...props, href }),
}));

vi.mock('@/components/ui/tabs', () => ({
    Tabs: ({ children }: { children: ReactNode }) => children,
    TabsList: () => null,
    TabsTrigger: () => null,
    TabsContent: ({ value, children }: { value: string; children: ReactNode }) =>
        value === 'documents' ? children : null,
}));

const stages = [
    { value: 'initiation', display_name: 'Procurement Initiation' },
    { value: 'rfq', display_name: 'Request for Quotation' },
    { value: 'abstract', display_name: 'Abstract of Quotations' },
];

type Documents = ComponentProps<typeof ShowProcurement>['procurement']['documents'];

function file(file_key: string): Documents['groups'][number]['documents'][number] {
    return {
        file_key,
        name: 'Quotation',
        document_type: 'quotation',
        file_size: '128 B',
        hash: 'document-hash',
        uploaded_at: '2026-12-02T00:00:00Z',
        uploaded_at_label: 'Dec 2, 2026',
        viewer_url: `/pdf-viewer/${file_key}`,
        download_url: `/files/${file_key}`,
        txid: null,
        latest_correction: null,
    };
}

function renderDocuments(documents: Documents, currentStage: string) {
    const currentIndex = stages.findIndex((stage) => stage.value === currentStage);
    return renderToStaticMarkup(
        createElement(ShowProcurement, {
            procurement: {
                id: 'PR-2026-001-0001',
                title: 'Office supplies',
                documents,
                timeline: [],
                status: {
                    stage: currentStage,
                    stage_formatted: stages[currentIndex].display_name,
                    stage_order: currentIndex + 1,
                    total_stages: stages.length,
                    current_status: 'active',
                    timestamp: '',
                    formatted_date: '',
                    formatted_date_only: '',
                    progress: 0,
                    phase: 'procurement',
                    phase_display_name: 'Procurement',
                },
            },
            workflow: {
                mode: 'small_value_procurement',
                name: 'Small Value Procurement',
                stages: stages.map((stage, index) => ({
                    ...stage,
                    url: '',
                    is_completed: index < currentIndex,
                    is_current: index === currentIndex,
                    is_optional: false,
                })),
            },
            canCorrectProcurement: false,
        }),
    );
}

describe('procurement documents', () => {
    it('shows a notice when the current stage has no files', () => {
        const html = renderDocuments(
            {
                count: 1,
                has_current_stage_documents: false,
                groups: [
                    {
                        stage_id: 'rfq',
                        label: 'Request for Quotation',
                        is_current: false,
                        documents: [file('rfq.pdf')],
                    },
                ],
            },
            'abstract',
        );

        expect(html).toContain('No documents have been uploaded for Abstract of Quotations yet.');
        expect(html).not.toContain('Current stage');
        expect(html).toContain('Request for Quotation');
        expect(html).toContain('href="/pdf-viewer/rfq.pdf"');
    });

    it('renders the server-provided count, order, and current-stage badge', () => {
        const html = renderDocuments(
            {
                count: 3,
                has_current_stage_documents: true,
                groups: [
                    {
                        stage_id: 'rfq',
                        label: 'Request for Quotation',
                        is_current: true,
                        documents: [file('second.pdf'), file('first.pdf')],
                    },
                    {
                        stage_id: 'abstract',
                        label: 'Abstract of Quotations',
                        is_current: false,
                        documents: [file('quotes.pdf')],
                    },
                ],
            },
            'rfq',
        );

        const links = [...html.matchAll(/href="\/pdf-viewer\/([^"]+)"/g)].map((match) => match[1]);
        expect(links).toEqual(['second.pdf', 'first.pdf', 'quotes.pdf']);
        expect(html).toContain('3 files');
        expect(html).toContain('Current stage');
        expect(html).not.toContain('No documents have been uploaded');
    });
});
