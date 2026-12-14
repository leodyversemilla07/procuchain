import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import AppLayout from '@/layouts/app-layout';
import { Head, router } from '@inertiajs/react';
import { FileText, RotateCcw, Save } from 'lucide-react';
import { useState } from 'react';
import { toast } from '@/components/ui/toast';

interface Document {
    value: string;
    display_name: string;
    description: string;
}
interface Mode {
    value: string;
    display_name: string;
}
interface Stage {
    value: string;
    display_name: string;
    description: string;
    phase_display_name: string;
}
interface Props {
    mode: Mode;
    stage: Stage;
    currentRequiredDocuments: string[];
    currentOptionalDocuments: string[];
    allDocuments: Document[];
}

export default function StageDocumentConfigEdit({
    mode,
    stage,
    currentRequiredDocuments,
    currentOptionalDocuments,
    allDocuments,
}: Props) {
    const [required, setRequired] = useState(currentRequiredDocuments);
    const [optional, setOptional] = useState(currentOptionalDocuments);
    const assign = (value: string, type: 'required' | 'optional', checked: boolean) => {
        const current = type === 'required' ? required : optional;
        const setter = type === 'required' ? setRequired : setOptional;
        const other = type === 'required' ? optional : required;
        if (checked) {
            setter([...current, value]);
            (type === 'required' ? setOptional : setRequired)(other.filter((document) => document !== value));
        } else setter(current.filter((document) => document !== value));
    };
    const save = () =>
        router.put(
            `/admin/stage-documents/${mode.value}/${stage.value}`,
            { required_documents: required, optional_documents: optional },
            {
                onSuccess: () => toast.add({ type: 'success', title: 'Stage documents saved' }),
                onError: () => toast.add({ type: 'error', title: 'Could not save stage documents' }),
            },
        );
    const reset = () =>
        router.post(
            `/admin/stage-documents/${mode.value}/${stage.value}/reset`,
            {},
            { onSuccess: () => toast.add({ type: 'success', title: 'Stage documents reset to defaults' }) },
        );
    return (
        <AppLayout
            breadcrumbs={[
                { title: 'Admin Dashboard', href: '/admin/dashboard' },
                { title: 'Stage Document Configuration', href: `/admin/stage-documents?mode=${mode.value}` },
                { title: stage.display_name, href: `/admin/stage-documents/${mode.value}/${stage.value}/edit` },
            ]}
        >
            <Head title={`Configure ${stage.display_name}`} />
            <div className="flex flex-1 flex-col gap-6 p-4 sm:p-6">
                <HeroCard
                    icon={FileText}
                    title={`Configure ${stage.display_name}`}
                    description="Choose which documents are required or optional for this stage."
                    actions={
                        <>
                            <Button variant="outline" onClick={reset}>
                                <RotateCcw data-icon="inline-start" />
                                Reset
                            </Button>
                            <Button onClick={save}>
                                <Save data-icon="inline-start" />
                                Save changes
                            </Button>
                        </>
                    }
                />
                <Card>
                    <CardHeader>
                        <div className="flex flex-wrap items-center gap-2">
                            <CardTitle>{stage.display_name}</CardTitle>
                            <Badge variant="outline">{mode.display_name}</Badge>
                        </div>
                        <CardDescription>
                            {stage.phase_display_name} · {stage.description}
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-3">
                        {allDocuments.map((document) => (
                            <div
                                key={document.value}
                                className="grid gap-3 rounded-lg border p-4 md:grid-cols-[1fr_auto_auto] md:items-center"
                            >
                                <div>
                                    <p className="font-medium">{document.display_name}</p>
                                    <p className="text-muted-foreground text-sm">{document.description}</p>
                                </div>
                                <label className="flex items-center gap-2 text-sm">
                                    <Checkbox
                                        checked={required.includes(document.value)}
                                        onCheckedChange={(checked) =>
                                            assign(document.value, 'required', checked === true)
                                        }
                                    />{' '}
                                    Required
                                </label>
                                <label className="flex items-center gap-2 text-sm">
                                    <Checkbox
                                        checked={optional.includes(document.value)}
                                        onCheckedChange={(checked) =>
                                            assign(document.value, 'optional', checked === true)
                                        }
                                    />{' '}
                                    Optional
                                </label>
                            </div>
                        ))}
                    </CardContent>
                </Card>
            </div>
        </AppLayout>
    );
}
