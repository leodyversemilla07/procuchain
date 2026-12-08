import { Head } from '@inertiajs/react';
import { AlertCircle, Building2, CheckCircle2, DollarSign, FileText, Save, Trash2, Upload } from 'lucide-react';

import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Field, FieldDescription, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Spinner } from '@/components/ui/spinner';

import {
    useProcurementInitiation,
    type CategoryOption,
    type NegotiatedProcurementTypeOption,
    type ProcurementModeOption,
} from '@/hooks/use-procurement-initiation';
import AppLayout from '@/layouts/app-layout';

interface ProcurementInitiationFormProps {
    categories?: CategoryOption[];
    procurementModes?: ProcurementModeOption[];
    negotiatedProcurementTypes?: NegotiatedProcurementTypeOption[];
}

export default function ProcurementInitiationForm({
    categories = [],
    procurementModes = [],
    negotiatedProcurementTypes = [],
}: ProcurementInitiationFormProps) {
    const {
        breadcrumbs,
        data,
        processing,
        errors,
        hasError,
        handleFieldChange,
        hasDraft,
        draftSavedAt,
        isSavingDraft,
        showDraftBanner,
        loadDraft,
        saveDraft,
        clearDraft,
        restoreDraft,
        discardDraft,
        prPrefix,
        prYear,
        prSequence1,
        prSequence2,
        handlePrPartChange,
        selectedDescriptionLabel,
        selectedOfficeLabel,
        selectedEndUserLabel,
        selectedMode,
        isFormValid,
        onSubmit,
        PROCUREMENT_DESCRIPTIONS,
        FUNDING_SOURCES,
        MUNICIPAL_OFFICES,
        categories: hookCategories,
        procurementModes: hookProcurementModes,
        negotiatedProcurementTypes: hookNegotiatedTypes,
    } = useProcurementInitiation({ categories, procurementModes, negotiatedProcurementTypes });

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Initiate Procurement" />

            <div className="from-background to-muted/20 flex h-full flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                {/* Draft Recovery Banner */}
                {showDraftBanner && (
                    <Card className="bg-muted/50/50 dark:bg-muted/50/20 border-amber-500/50">
                        <CardContent className="flex flex-col gap-3 p-4 sm:flex-row sm:items-center sm:justify-between">
                            <div className="flex items-start gap-3">
                                <AlertCircle />
                                <div>
                                    <p className="text-muted-foreground dark:text-muted-foreground font-medium">
                                        You have an unsaved draft
                                    </p>
                                    <p className="text-muted-foreground dark:text-muted-foreground text-sm">
                                        Last saved: {draftSavedAt ? new Date(draftSavedAt).toLocaleString() : 'Unknown'}
                                    </p>
                                </div>
                            </div>
                            <div className="flex gap-2">
                                <Button
                                    type="button"
                                    variant="outline"
                                    size="sm"
                                    onClick={discardDraft}
                                    className="text-muted-foreground hover:bg-muted dark:text-muted-foreground dark:hover:bg-muted/30 border-amber-500/50"
                                >
                                    <Trash2 />
                                    Discard
                                </Button>
                                <Button
                                    type="button"
                                    size="sm"
                                    onClick={() => {
                                        const draft = loadDraft();
                                        if (draft) restoreDraft(draft);
                                    }}
                                    className="bg-muted-foreground hover:bg-muted-foreground/90 text-white"
                                >
                                    <Save />
                                    Restore Draft
                                </Button>
                            </div>
                        </CardContent>
                    </Card>
                )}

                {/* Page Header */}
                <HeroCard
                    icon={FileText}
                    title="Procurement Initiation"
                    description={
                        <>
                            Create a new procurement request with all required information per RA 12009 (NGPA).
                            <span className="hidden sm:inline">
                                {' '}
                                Documents will be uploaded progressively after creation.
                            </span>
                        </>
                    }
                    actions={
                        hasDraft &&
                        !showDraftBanner &&
                        draftSavedAt && (
                            <Badge variant="secondary" className="gap-1.5 text-xs">
                                <Save />
                                Draft saved {new Date(draftSavedAt).toLocaleTimeString()}
                            </Badge>
                        )
                    }
                />

                <form onSubmit={onSubmit} className="flex flex-col gap-4 sm:gap-6">
                    {/* Section 1: Basic Information */}
                    <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                        <CardHeader className="flex flex-col gap-1 pb-2 sm:pb-4">
                            <CardTitle className="flex items-center gap-2 text-lg font-semibold sm:text-xl">
                                <FileText />
                                Basic Information
                            </CardTitle>
                            <CardDescription className="text-muted-foreground text-sm">
                                Required procurement details per RA 12009 (NGPA)
                            </CardDescription>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-4 gap-6 p-4 sm:flex sm:p-6">
                            {/* PR Number and PPMP Reference - Grid */}
                            <div className="grid gap-4 sm:gap-6 lg:grid-cols-2">
                                {/* PR Number */}
                                <Field>
                                    <FieldLabel htmlFor="pr_prefix">
                                        Purchase Request Number
                                        <span className="text-destructive ml-1 text-xs">*</span>
                                    </FieldLabel>
                                    <FieldDescription>
                                        Format: PR-YYYY-000-0000 (e.g., PR-2025-001-0001)
                                    </FieldDescription>
                                    <div className="mt-2 flex flex-wrap items-center gap-2 sm:flex-nowrap">
                                        <Input
                                            id="pr_prefix"
                                            name="pr_prefix"
                                            value={prPrefix}
                                            onChange={(e) => handlePrPartChange('prefix', e.target.value)}
                                            className={
                                                hasError('pr_number')
                                                    ? 'border-destructive ring-destructive/30 w-14 sm:w-16'
                                                    : 'w-14 sm:w-16'
                                            }
                                            maxLength={3}
                                            placeholder="PR"
                                            disabled
                                            readOnly
                                        />
                                        <span className="text-muted-foreground">-</span>
                                        <Input
                                            id="pr_year"
                                            name="pr_year"
                                            value={prYear}
                                            onChange={(e) => handlePrPartChange('year', e.target.value)}
                                            className={
                                                hasError('pr_number')
                                                    ? 'border-destructive ring-destructive/30 w-16 sm:w-20'
                                                    : 'w-16 sm:w-20'
                                            }
                                            maxLength={4}
                                            placeholder="YYYY"
                                            disabled
                                            readOnly
                                        />
                                        <span className="text-muted-foreground">-</span>
                                        <Input
                                            id="pr_sequence1"
                                            name="pr_sequence1"
                                            value={prSequence1}
                                            onChange={(e) => handlePrPartChange('seq1', e.target.value)}
                                            className={
                                                hasError('pr_number')
                                                    ? 'border-destructive ring-destructive/30 w-14 sm:w-16'
                                                    : 'w-14 sm:w-16'
                                            }
                                            maxLength={3}
                                            placeholder="000"
                                        />
                                        <span className="text-muted-foreground">-</span>
                                        <Input
                                            id="pr_sequence2"
                                            name="pr_sequence2"
                                            value={prSequence2}
                                            onChange={(e) => handlePrPartChange('seq2', e.target.value)}
                                            className={
                                                hasError('pr_number')
                                                    ? 'border-destructive ring-destructive/30 w-16 sm:w-20'
                                                    : 'w-16 sm:w-20'
                                            }
                                            maxLength={4}
                                            placeholder="0000"
                                        />
                                    </div>
                                    {hasError('pr_number') && <FieldError>{errors.pr_number}</FieldError>}
                                </Field>

                                {/* AIP Code Reference */}
                                <Field>
                                    <FieldLabel htmlFor="app_reference">
                                        AIP Code Reference
                                        <span className="text-destructive ml-1 text-xs">*</span>
                                    </FieldLabel>
                                    <FieldDescription>
                                        Reference number from the Annual Investment Plan
                                    </FieldDescription>
                                    <Input
                                        id="app_reference"
                                        name="app_reference"
                                        value={data.app_reference}
                                        onChange={(e) => handleFieldChange('app_reference', e.target.value)}
                                        className={
                                            hasError('app_reference') ? 'border-destructive ring-destructive/30' : ''
                                        }
                                        placeholder="e.g., AIP-2025-001"
                                    />
                                    {hasError('app_reference') && <FieldError>{errors.app_reference}</FieldError>}
                                </Field>
                            </div>

                            {/* Title and Description - Grid */}
                            <div className="grid gap-4 sm:gap-6 lg:grid-cols-2">
                                {/* Title */}
                                <Field>
                                    <FieldLabel htmlFor="title">
                                        Procurement Title
                                        <span className="text-destructive ml-1 text-xs">*</span>
                                    </FieldLabel>
                                    <FieldDescription>A clear and concise title for this procurement</FieldDescription>
                                    <Input
                                        id="title"
                                        name="title"
                                        value={data.title}
                                        onChange={(e) => handleFieldChange('title', e.target.value)}
                                        className={hasError('title') ? 'border-destructive ring-destructive/30' : ''}
                                        placeholder="e.g., Procurement of Office Supplies"
                                    />
                                    {hasError('title') && <FieldError>{errors.title}</FieldError>}
                                </Field>

                                {/* Description */}
                                <Field>
                                    <FieldLabel htmlFor="description">
                                        Description
                                        <span className="text-destructive ml-1 text-xs">*</span>
                                    </FieldLabel>
                                    <FieldDescription>Type of items/services to be procured</FieldDescription>
                                    <Select
                                        id="description"
                                        value={data.description}
                                        onValueChange={(value) => {
                                            if (!value) return;
                                            handleFieldChange('description', value);
                                            if (value !== 'Other') {
                                                handleFieldChange('other_description', '');
                                            }
                                        }}
                                    >
                                        <SelectTrigger
                                            className={
                                                hasError('description') ? 'border-destructive ring-destructive/30' : ''
                                            }
                                        >
                                            <SelectValue placeholder="Select description">
                                                {() => selectedDescriptionLabel}
                                            </SelectValue>
                                        </SelectTrigger>
                                        <SelectContent className="max-h-60 overflow-y-auto">
                                            <SelectGroup>
                                                {PROCUREMENT_DESCRIPTIONS.map((desc) => (
                                                    <SelectItem key={desc.value} value={desc.value}>
                                                        {desc.label}
                                                    </SelectItem>
                                                ))}
                                            </SelectGroup>
                                        </SelectContent>
                                    </Select>
                                    {hasError('description') && <FieldError>{errors.description}</FieldError>}
                                    {data.description === 'Other' && (
                                        <div className="mt-3">
                                            <Input
                                                id="other_description"
                                                name="other_description"
                                                type="text"
                                                value={data.other_description}
                                                onChange={(e) => handleFieldChange('other_description', e.target.value)}
                                                className={
                                                    hasError('other_description')
                                                        ? 'border-destructive ring-destructive/30'
                                                        : ''
                                                }
                                                placeholder="Please specify the description"
                                            />
                                            {hasError('other_description') && (
                                                <FieldError>{errors.other_description}</FieldError>
                                            )}
                                        </div>
                                    )}
                                </Field>
                            </div>
                        </CardContent>
                    </Card>

                    {/* Section 2: Classification & Budget */}
                    <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                        <CardHeader className="flex flex-col gap-1 pb-2 sm:pb-4">
                            <CardTitle className="flex items-center gap-2 text-lg font-semibold sm:text-xl">
                                <DollarSign />
                                Classification &amp; Budget
                            </CardTitle>
                            <CardDescription className="text-muted-foreground text-sm">
                                Procurement type and approved contract budget
                            </CardDescription>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-4 gap-6 p-4 sm:flex sm:p-6">
                            {/* Category and Funding Source - Grid */}
                            <div className="grid gap-4 sm:gap-6 lg:grid-cols-2">
                                {/* Category */}
                                <Field>
                                    <FieldLabel>
                                        Category
                                        <span className="text-destructive">*</span>
                                    </FieldLabel>
                                    <RadioGroup
                                        value={data.category}
                                        onValueChange={(value) => handleFieldChange('category', value)}
                                        className="mt-2 grid gap-2"
                                    >
                                        {hookCategories.map((category) => (
                                            <div
                                                key={category.value}
                                                className={`flex items-center gap-3 rounded-lg border p-3 transition-colors ${
                                                    data.category === category.value
                                                        ? 'border-primary bg-primary/5'
                                                        : 'border-input hover:bg-muted/50'
                                                } ${hasError('category') ? 'border-destructive' : ''}`}
                                            >
                                                <RadioGroupItem
                                                    value={category.value}
                                                    id={`category-${category.value}`}
                                                />
                                                <FieldLabel
                                                    htmlFor={`category-${category.value}`}
                                                    className="flex-1 cursor-pointer font-medium"
                                                >
                                                    {category.label}
                                                </FieldLabel>
                                            </div>
                                        ))}
                                    </RadioGroup>
                                    {hasError('category') && <FieldError>{errors.category}</FieldError>}
                                </Field>

                                {/* Funding Source */}
                                <Field>
                                    <FieldLabel>
                                        Funding Source
                                        <span className="text-destructive ml-1 text-xs">*</span>
                                    </FieldLabel>
                                    <RadioGroup
                                        value={data.funding_source}
                                        onValueChange={(value) => {
                                            handleFieldChange('funding_source', value);
                                            if (value !== 'Other Sources') {
                                                handleFieldChange('other_funding_source', '');
                                            }
                                        }}
                                        className="mt-2 grid grid-cols-1 gap-2 sm:grid-cols-2"
                                    >
                                        {FUNDING_SOURCES.map((source) => (
                                            <div key={source.value} className="flex items-center gap-2">
                                                <RadioGroupItem
                                                    value={source.value}
                                                    id={`funding-${source.value}`}
                                                    className={hasError('funding_source') ? 'border-destructive' : ''}
                                                />
                                                <FieldLabel
                                                    htmlFor={`funding-${source.value}`}
                                                    className="cursor-pointer text-sm font-normal"
                                                >
                                                    {source.label}
                                                </FieldLabel>
                                            </div>
                                        ))}
                                    </RadioGroup>
                                    {hasError('funding_source') && <FieldError>{errors.funding_source}</FieldError>}
                                    {data.funding_source === 'Other Sources' && (
                                        <div className="mt-3">
                                            <Input
                                                id="other_funding_source"
                                                name="other_funding_source"
                                                type="text"
                                                value={data.other_funding_source}
                                                onChange={(e) =>
                                                    handleFieldChange('other_funding_source', e.target.value)
                                                }
                                                className={
                                                    hasError('other_funding_source')
                                                        ? 'border-destructive ring-destructive/30'
                                                        : ''
                                                }
                                                placeholder="Please specify the funding source"
                                            />
                                            {hasError('other_funding_source') && (
                                                <FieldError>{errors.other_funding_source}</FieldError>
                                            )}
                                        </div>
                                    )}
                                </Field>
                            </div>

                            {/* Procurement Mode and ABC Amount - Grid */}
                            <div className="grid gap-4 sm:gap-6 lg:grid-cols-2">
                                {/* Procurement Mode */}
                                <Field>
                                    <FieldLabel>
                                        Procurement Mode
                                        <span className="text-destructive ml-1 text-xs">*</span>
                                    </FieldLabel>
                                    <RadioGroup
                                        value={data.procurement_mode}
                                        onValueChange={(value) => {
                                            handleFieldChange('procurement_mode', value);
                                            if (value !== 'negotiated_procurement') {
                                                handleFieldChange('negotiated_procurement_type', '');
                                            }
                                        }}
                                        className="mt-2 grid gap-2"
                                    >
                                        {hookProcurementModes.map((mode) => (
                                            <div
                                                key={mode.value}
                                                className={`flex items-center gap-3 rounded-lg border p-3 transition-colors ${
                                                    data.procurement_mode === mode.value
                                                        ? 'border-primary bg-primary/5'
                                                        : 'border-input hover:bg-muted/50'
                                                } ${hasError('procurement_mode') ? 'border-destructive' : ''}`}
                                            >
                                                <RadioGroupItem value={mode.value} id={`mode-${mode.value}`} />
                                                <FieldLabel
                                                    htmlFor={`mode-${mode.value}`}
                                                    className="flex-1 cursor-pointer"
                                                >
                                                    <span className="font-medium">{mode.label}</span>
                                                    {mode.threshold && (
                                                        <span className="text-muted-foreground ml-2 text-xs">
                                                            (≤ ₱{mode.threshold.toLocaleString()})
                                                        </span>
                                                    )}
                                                </FieldLabel>
                                            </div>
                                        ))}
                                    </RadioGroup>
                                    {hasError('procurement_mode') && <FieldError>{errors.procurement_mode}</FieldError>}

                                    {/* Negotiated Procurement Sub-types */}
                                    {data.procurement_mode === 'negotiated_procurement' && (
                                        <div className="border-primary/30 mt-4 ml-6 flex flex-col gap-3 border-l-2 pl-4">
                                            <FieldLabel className="text-sm">
                                                Type of Negotiated Procurement
                                                <span className="text-destructive ml-1 text-xs">*</span>
                                            </FieldLabel>
                                            <FieldDescription className="text-xs">
                                                Select the applicable type for this procurement
                                            </FieldDescription>
                                            <RadioGroup
                                                value={data.negotiated_procurement_type}
                                                onValueChange={(value) =>
                                                    handleFieldChange('negotiated_procurement_type', value)
                                                }
                                                className="grid gap-2"
                                            >
                                                {hookNegotiatedTypes.map((type) => (
                                                    <div
                                                        key={type.value}
                                                        className={`flex items-center gap-3 rounded-lg border p-2.5 transition-colors ${
                                                            data.negotiated_procurement_type === type.value
                                                                ? 'border-primary bg-primary/5'
                                                                : 'border-input hover:bg-muted/50'
                                                        } ${hasError('negotiated_procurement_type') ? 'border-destructive' : ''}`}
                                                    >
                                                        <RadioGroupItem
                                                            value={type.value}
                                                            id={`neg-type-${type.value}`}
                                                        />
                                                        <FieldLabel
                                                            htmlFor={`neg-type-${type.value}`}
                                                            className="flex-1 cursor-pointer text-sm font-medium"
                                                        >
                                                            {type.label}
                                                        </FieldLabel>
                                                    </div>
                                                ))}
                                            </RadioGroup>
                                            {hasError('negotiated_procurement_type') && (
                                                <FieldError>{errors.negotiated_procurement_type}</FieldError>
                                            )}
                                        </div>
                                    )}
                                </Field>

                                {/* ABC Amount */}
                                <Field>
                                    <FieldLabel htmlFor="abc_amount">
                                        ABC Amount (₱)
                                        <span className="text-destructive ml-1 text-xs">*</span>
                                    </FieldLabel>
                                    <FieldDescription>
                                        Approved Budget for the Contract - the maximum amount allocated
                                    </FieldDescription>
                                    <div className="relative">
                                        <span className="text-muted-foreground pointer-events-none absolute top-1/2 left-3 -translate-y-1/2">
                                            ₱
                                        </span>
                                        <Input
                                            id="abc_amount"
                                            name="abc_amount"
                                            type="text"
                                            inputMode="decimal"
                                            value={(() => {
                                                if (!data.abc_amount) return '';
                                                const hasTrailingDecimal = data.abc_amount.endsWith('.');
                                                const decimalParts = data.abc_amount.split('.');
                                                const decimalDigits = decimalParts[1] || '';
                                                const integerPart = decimalParts[0];
                                                const formattedInteger = integerPart
                                                    ? parseInt(integerPart, 10).toLocaleString('en-PH')
                                                    : '';
                                                if (hasTrailingDecimal) return formattedInteger + '.';
                                                if (decimalDigits) return formattedInteger + '.' + decimalDigits;
                                                return formattedInteger;
                                            })()}
                                            onChange={(e) => {
                                                const rawValue = e.target.value.replace(/,/g, '');
                                                if (rawValue === '' || /^\d*\.?\d{0,2}$/.test(rawValue)) {
                                                    handleFieldChange('abc_amount', rawValue);
                                                }
                                            }}
                                            className={`pl-7 ${hasError('abc_amount') ? 'border-destructive ring-destructive/30' : ''}`}
                                            placeholder="0.00"
                                        />
                                    </div>
                                    {hasError('abc_amount') && <FieldError>{errors.abc_amount}</FieldError>}
                                </Field>
                            </div>
                        </CardContent>
                        {selectedMode && (selectedMode.requires_philgeps || selectedMode.requires_bac_resolution) && (
                            <CardFooter className="bg-muted/30 border-t px-4 py-3 sm:px-6 sm:py-4">
                                <div className="flex flex-wrap items-center gap-2">
                                    <span className="text-muted-foreground text-xs font-medium sm:text-sm">
                                        Requirements:
                                    </span>
                                    {selectedMode.requires_philgeps && (
                                        <Badge
                                            variant="outline"
                                            className="text-muted-foreground dark:text-muted-foreground border-amber-500"
                                        >
                                            PhilGEPS Required
                                        </Badge>
                                    )}
                                    {selectedMode.requires_bac_resolution && (
                                        <Badge
                                            variant="outline"
                                            className="text-primary dark:text-primary border-blue-500"
                                        >
                                            BAC Resolution Required
                                        </Badge>
                                    )}
                                </div>
                            </CardFooter>
                        )}
                    </Card>

                    {/* Section 3: Office & Purpose */}
                    <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                        <CardHeader className="flex flex-col gap-1 pb-2 sm:pb-4">
                            <CardTitle className="flex items-center gap-2 text-lg font-semibold sm:text-xl">
                                <Building2 />
                                Office &amp; Purpose
                            </CardTitle>
                            <CardDescription className="text-muted-foreground text-sm">
                                Requesting office and procurement justification
                            </CardDescription>
                        </CardHeader>
                        <CardContent className="flex flex-col gap-4 gap-6 p-4 sm:flex sm:p-6">
                            <div className="grid gap-4 sm:gap-6 lg:grid-cols-2">
                                {/* Office */}
                                <Field>
                                    <FieldLabel htmlFor="office">
                                        Office
                                        <span className="text-destructive">*</span>
                                    </FieldLabel>
                                    <FieldDescription>Select the office requesting this procurement</FieldDescription>
                                    <Select
                                        id="office"
                                        value={data.office}
                                        onValueChange={(value) => value && handleFieldChange('office', value)}
                                    >
                                        <SelectTrigger
                                            className={
                                                hasError('office') ? 'border-destructive ring-destructive/30' : ''
                                            }
                                        >
                                            <SelectValue placeholder="Select office">
                                                {() => selectedOfficeLabel}
                                            </SelectValue>
                                        </SelectTrigger>
                                        <SelectContent className="max-h-60 overflow-y-auto">
                                            <SelectGroup>
                                                {MUNICIPAL_OFFICES.map((office) => (
                                                    <SelectItem key={office.value} value={office.value}>
                                                        {office.label}
                                                    </SelectItem>
                                                ))}
                                            </SelectGroup>
                                        </SelectContent>
                                    </Select>
                                    {hasError('office') && <FieldError>{errors.office}</FieldError>}
                                </Field>

                                {/* End User */}
                                <Field>
                                    <FieldLabel htmlFor="end_user">End User (Optional)</FieldLabel>
                                    <FieldDescription>
                                        If different from the office, specify the actual end user
                                    </FieldDescription>
                                    <Select
                                        id="end_user"
                                        value={data.end_user}
                                        onValueChange={(value) => {
                                            if (!value) return;
                                            handleFieldChange('end_user', value);
                                            if (value !== 'Other') {
                                                handleFieldChange('other_end_user', '');
                                            }
                                        }}
                                    >
                                        <SelectTrigger>
                                            <SelectValue placeholder="Same as Office">
                                                {() => selectedEndUserLabel}
                                            </SelectValue>
                                        </SelectTrigger>
                                        <SelectContent className="max-h-60 overflow-y-auto">
                                            <SelectGroup>
                                                {MUNICIPAL_OFFICES.map((office) => (
                                                    <SelectItem key={office.value} value={office.value}>
                                                        {office.label}
                                                    </SelectItem>
                                                ))}
                                                <SelectItem value="Other">Other (Please specify)</SelectItem>
                                            </SelectGroup>
                                        </SelectContent>
                                    </Select>
                                    {data.end_user === 'Other' && (
                                        <div className="mt-3">
                                            <Input
                                                id="other_end_user"
                                                name="other_end_user"
                                                type="text"
                                                value={data.other_end_user}
                                                onChange={(e) => handleFieldChange('other_end_user', e.target.value)}
                                                className={
                                                    hasError('other_end_user')
                                                        ? 'border-destructive ring-destructive/30'
                                                        : ''
                                                }
                                                placeholder="Please specify the end user"
                                            />
                                            {hasError('other_end_user') && (
                                                <FieldError>{errors.other_end_user}</FieldError>
                                            )}
                                        </div>
                                    )}
                                </Field>

                                {/* Prepared By */}
                                <Field>
                                    <FieldLabel htmlFor="prepared_by">
                                        Prepared By
                                        <span className="text-destructive ml-1 text-xs">*</span>
                                    </FieldLabel>
                                    <FieldDescription>Name of the person preparing this request</FieldDescription>
                                    <Input
                                        id="prepared_by"
                                        name="prepared_by"
                                        value={data.prepared_by}
                                        onChange={(e) => handleFieldChange('prepared_by', e.target.value)}
                                        className={
                                            hasError('prepared_by') ? 'border-destructive ring-destructive/30' : ''
                                        }
                                        placeholder="Full Name"
                                    />
                                    {hasError('prepared_by') && <FieldError>{errors.prepared_by}</FieldError>}
                                </Field>
                            </div>
                        </CardContent>
                    </Card>

                    {/* Next Steps Info */}
                    <Card className="border-sidebar-border/70 dark:border-sidebar-border bg-muted/30 shadow-md">
                        <CardHeader className="flex flex-col gap-1 pb-2 sm:pb-4">
                            <CardTitle className="flex items-center gap-2 text-lg font-semibold sm:text-xl">
                                <Upload className="text-primary" />
                                Next: Progressive Document Upload
                            </CardTitle>
                            <CardDescription className="text-muted-foreground text-sm">
                                After creating this procurement, you'll be redirected to upload required documents
                                progressively.
                                <span className="hidden sm:inline">
                                    {' '}
                                    You can upload them one at a time and save your progress.
                                </span>
                            </CardDescription>
                        </CardHeader>
                    </Card>

                    {/* Submit Button */}
                    <Card className="border-sidebar-border/70 dark:border-sidebar-border shadow-md">
                        <CardContent className="p-4 sm:p-6">
                            <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between sm:gap-4">
                                <div className="flex items-center gap-2">
                                    <p className="text-muted-foreground text-sm">
                                        All fields marked with <span className="text-destructive">*</span> are required
                                    </p>
                                    {hasDraft && (
                                        <Button
                                            type="button"
                                            variant="ghost"
                                            size="sm"
                                            onClick={clearDraft}
                                            className="text-muted-foreground hover:text-destructive h-auto p-1 text-xs"
                                        >
                                            <Trash2 data-icon="inline-start" />
                                            Clear Draft
                                        </Button>
                                    )}
                                </div>
                                <div className="flex flex-col gap-2 sm:flex-row">
                                    <Button
                                        type="button"
                                        variant="outline"
                                        onClick={saveDraft}
                                        disabled={isSavingDraft || processing}
                                        className="flex h-10 w-full items-center gap-2 text-sm sm:h-11 sm:w-auto"
                                    >
                                        {isSavingDraft ? (
                                            <>
                                                <Spinner />
                                                Saving...
                                            </>
                                        ) : (
                                            <>
                                                <Save />
                                                Save Draft
                                            </>
                                        )}
                                    </Button>
                                    <Button
                                        type="submit"
                                        disabled={processing || !isFormValid()}
                                        className="flex h-10 w-full items-center gap-2 text-sm sm:h-11 sm:w-auto sm:min-w-[200px] sm:text-base"
                                    >
                                        {processing ? (
                                            <>
                                                <Spinner />
                                                Creating...
                                            </>
                                        ) : (
                                            <>
                                                <CheckCircle2 />
                                                Create Procurement
                                            </>
                                        )}
                                    </Button>
                                </div>
                            </div>
                        </CardContent>
                    </Card>
                </form>
            </div>
        </AppLayout>
    );
}
