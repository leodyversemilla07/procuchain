import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { Label } from '@/components/ui/label';
import { AdminSettingsHeader } from '@/components/admin/admin-settings-header';
import AppLayout from '@/layouts/app-layout';
import { Head, Link, router } from '@inertiajs/react';
import { RotateCcw, Save } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';

interface Stage {
    value: string;
    display_name: string;
    description: string;
    phase_display_name: string;
}
interface Mode {
    value: string;
    display_name: string;
    description: string;
    irr_section: string;
}
interface Props {
    mode: Mode;
    currentStages: string[];
    currentOptionalStages: string[];
    defaultStages: string[];
    defaultOptionalStages: string[];
    allStages: Stage[];
}

export default function WorkflowConfigEdit({ mode, currentStages, currentOptionalStages, allStages }: Props) {
    const [stages, setStages] = useState(currentStages);
    const [optional, setOptional] = useState(currentOptionalStages);
    const toggle = (values: string[], value: string, setter: (next: string[]) => void) =>
        setter(values.includes(value) ? values.filter((item) => item !== value) : [...values, value]);
    const save = () =>
        router.put(
            `/admin/workflow-config/${mode.value}`,
            { stages, optional_stages: optional.filter((stage) => stages.includes(stage)) },
            {
                onSuccess: () => toast.success('Workflow configuration saved'),
                onError: () => toast.error('Could not save workflow configuration'),
            },
        );
    const reset = () =>
        router.post(
            `/admin/workflow-config/${mode.value}/reset`,
            {},
            { onSuccess: () => toast.success('Workflow reset to defaults') },
        );

    return (
        <AppLayout>
            <div className="flex flex-1 flex-col gap-6 p-4 sm:p-6">
                <Head title={`Configure ${mode.display_name}`} />
                <AdminSettingsHeader title={`Configure ${mode.display_name}`} />
                <div className="flex justify-between gap-3">
                    <Button variant="outline" nativeButton={false} render={<Link href="/admin/workflow-config" />}>
                        Back to workflows
                    </Button>
                    <div className="flex gap-2">
                        <Button variant="outline" onClick={reset}>
                            <RotateCcw /> Reset
                        </Button>
                        <Button onClick={save}>
                            <Save /> Save changes
                        </Button>
                    </div>
                </div>
                <Card>
                    <CardHeader>
                        <CardTitle>{mode.display_name}</CardTitle>
                        <CardDescription>{mode.irr_section} · Select stages and mark optional steps.</CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-3">
                        {allStages.map((stage) => {
                            const selected = stages.includes(stage.value);
                            return (
                                <div
                                    key={stage.value}
                                    className="flex flex-wrap items-center gap-3 rounded-lg border p-4"
                                >
                                    <Checkbox
                                        id={stage.value}
                                        checked={selected}
                                        onCheckedChange={() => toggle(stages, stage.value, setStages)}
                                    />
                                    <div className="min-w-0 flex-1">
                                        <Label htmlFor={stage.value}>{stage.display_name}</Label>
                                        <p className="text-muted-foreground text-sm">{stage.description}</p>
                                    </div>
                                    <Badge variant="outline">{stage.phase_display_name}</Badge>
                                    <label className="flex items-center gap-2 text-sm">
                                        <Checkbox
                                            checked={optional.includes(stage.value)}
                                            disabled={!selected}
                                            onCheckedChange={() => toggle(optional, stage.value, setOptional)}
                                        />{' '}
                                        Optional
                                    </label>
                                </div>
                            );
                        })}
                    </CardContent>
                </Card>
            </div>
        </AppLayout>
    );
}
