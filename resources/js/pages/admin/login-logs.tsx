import { HeroCard } from '@/components/hero-card';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Calendar } from '@/components/ui/calendar';
import { Card, CardContent, CardFooter, CardHeader, CardTitle } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldDescription, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Separator } from '@/components/ui/separator';
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import {
    Pagination,
    PaginationContent,
    PaginationItem,
    PaginationNext,
    PaginationPrevious,
} from '@/components/ui/pagination';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Textarea } from '@/components/ui/textarea';
import {
    type LoginLog,
    type LoginStatistics,
    formatDateTime,
    getSessionDuration,
    highlightSearchTerm,
    useLoginLogFilters,
} from '@/hooks/use-login-log-filters';
import AppLayout from '@/layouts/app-layout';
import type { BreadcrumbItem, SharedData } from '@/types';
import { Head, usePage } from '@inertiajs/react';
import { cn } from 'cn';
import { format } from 'date-fns';
import {
    Activity,
    AlertTriangle,
    Calendar as CalendarGlyph,
    Calendar as CalendarIcon,
    CheckCircle2,
    ChevronDown,
    Clock,
    Download,
    Eye,
    Filter,
    Globe,
    Lock,
    LockOpen,
    MapPin,
    Monitor,
    MoreVertical,
    QrCode,
    RefreshCw,
    Search,
    Shield,
    ShieldBan,
    ShieldCheck,
    Smartphone,
    Tablet,
    TrendingUp,
    User,
    X,
    XCircle,
} from 'lucide-react';
import { useState } from 'react';
import { toast } from '@/components/ui/toast';

const getDeviceIcon = (deviceType?: string) => {
    switch (deviceType?.toLowerCase()) {
        case 'mobile':
            return <Smartphone />;
        case 'tablet':
            return <Tablet />;
        default:
            return <Monitor />;
    }
};

const getRoleBadge = (role?: string) => {
    if (!role) return <span className="text-muted-foreground text-xs">-</span>;
    const variants: Record<string, 'default' | 'secondary' | 'destructive' | 'outline'> = {
        admin: 'destructive',
        super_admin: 'destructive',
        bac_secretariat: 'default',
        bac_chairperson: 'default',
        bac_member: 'secondary',
        bac_technical_working_group: 'secondary',
        procurement_officer: 'outline',
        end_user: 'outline',
        supplier: 'outline',
    };
    return (
        <Badge variant={variants[role.toLowerCase()] || 'secondary'} className="text-xs font-medium">
            {role.replace('_', ' ').toUpperCase()}
        </Badge>
    );
};

const getStatusBadge = (successful: boolean) => (
    <Badge variant={successful ? 'default' : 'destructive'}>{successful ? 'Success' : 'Failed'}</Badge>
);

const getDetailsDeviceIcon = (deviceType?: string) => {
    switch (deviceType?.toLowerCase()) {
        case 'mobile':
            return Smartphone;
        case 'tablet':
            return Tablet;
        case 'desktop':
        default:
            return Monitor;
    }
};

const formatDetailsDateTime = (dateString: string) => {
    try {
        const date = new Date(dateString);
        if (isNaN(date.getTime())) {
            return 'Invalid Date';
        }
        return date.toLocaleString('en-US', {
            weekday: 'short',
            year: 'numeric',
            month: 'short',
            day: 'numeric',
            hour: '2-digit',
            minute: '2-digit',
            second: '2-digit',
        });
    } catch {
        return 'Invalid Date';
    }
};

const getDetailsSessionDuration = (loginAt: string, logoutAt?: string) => {
    if (!logoutAt) return 'Active Session';

    try {
        const login = new Date(loginAt);
        const logout = new Date(logoutAt);
        const duration = logout.getTime() - login.getTime();
        const hours = Math.floor(duration / (1000 * 60 * 60));
        const minutes = Math.floor((duration % (1000 * 60 * 60)) / (1000 * 60));
        const seconds = Math.floor((duration % (1000 * 60)) / 1000);

        if (hours > 0) {
            return `${hours}h ${minutes}m ${seconds}s`;
        }
        if (minutes > 0) {
            return `${minutes}m ${seconds}s`;
        }
        return `${seconds}s`;
    } catch {
        return 'Unknown';
    }
};

const getRoleDisplayName = (role?: string) => {
    if (!role) return 'Unknown';
    return role.replace(/_/g, ' ').toUpperCase();
};

interface Props {
    recentLogins: LoginLog[];
    statistics: LoginStatistics;
    suspiciousActivities?: LoginLog[];
}

const breadcrumbs: BreadcrumbItem[] = [
    { title: 'Admin Dashboard', href: '/admin/dashboard' },
    { title: 'Login Logs', href: '/admin/login-logs' },
];

export default function LoginLogs({ recentLogins, statistics, suspiciousActivities }: Props) {
    const { status, error } = usePage<SharedData>().props;

    const {
        searchTerm,
        setSearchTerm,
        debouncedSearchTerm,
        selectedRole,
        setSelectedRole,
        selectedStatus,
        setSelectedStatus,
        selectedDeviceType,
        setSelectedDeviceType,
        selectedBrowser,
        setSelectedBrowser,
        dateRange,
        setDateRange,
        showAdvancedFilters,
        setShowAdvancedFilters,
        selectedCategory,
        setSelectedCategory,
        isLoading,
        isRefreshing,
        autoRefresh,
        setAutoRefresh,
        selectedLogs,
        isExporting,
        combinedPage,
        setCombinedPage,
        pageSize,
        setPageSize,
        combinedFilteredAndSortedLogs,
        paginatedCombinedLogs,
        totalCombinedPages,
        hasActiveFilters,
        getUniqueRoles,
        getUniqueBrowsers,
        getUniqueDeviceTypes,
        selectedLog,
        selectedLogCategory,
        isDetailsDialogOpen,
        setIsDetailsDialogOpen,
        ipToBlock,
        isBlockDialogOpen,
        setIsBlockDialogOpen,
        isBlocking,
        exportToCSV,
        handleRefresh,
        toggleSelectAll,
        toggleLogSelection,
        clearAllFilters,
        setDateRangePreset,
        handleViewDetails,
        handleBlockIpClick,
        handleBlockIpConfirm,
    } = useLoginLogFilters({
        recentLogins,
        suspiciousActivities,
        flash: {
            success: typeof status === 'string' ? status : undefined,
            error: typeof error === 'string' ? error : undefined,
        },
    });

    const [blockReason, setBlockReason] = useState('');
    const [blockDuration, setBlockDuration] = useState<'temporary' | 'permanent'>('permanent');

    const confirmIpBlock = async () => {
        await handleBlockIpConfirm(blockReason || 'Blocked due to suspicious activity', blockDuration);
        setBlockReason('');
        setBlockDuration('permanent');
    };

    const successRate =
        statistics.total_logins > 0 ? Math.round((statistics.successful_logins / statistics.total_logins) * 100) : 0;
    const categoryLabels = { all: 'All Categories', recent: 'Recent', suspicious: 'Suspicious' };
    const statusLabels: Record<string, string> = { all: 'All Statuses', success: 'Success', failed: 'Failed' };
    const loading = isLoading || isRefreshing;
    const DeviceIcon = getDetailsDeviceIcon(selectedLog?.device_type);

    const handlePageSizeChange = (size: number) => {
        setPageSize(size);
        setCombinedPage(1);
    };

    const canGoPrevious = combinedPage > 1;
    const canGoNext = combinedPage < totalCombinedPages;
    const pageSizeItems = [
        ...[10, 25, 50, 100, 250].map((size) => ({ value: String(size), label: String(size) })),
        { value: '9999', label: 'All' },
    ];

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Login Logs - Admin" />

            <div className="from-background to-muted/20 flex h-full flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={Shield}
                    title="Login Logs"
                    description="Monitor user login activities and security events"
                    actions={
                        <div className="flex flex-wrap items-center gap-2">
                            <Button onClick={handleRefresh} variant="outline" disabled={isRefreshing} size="sm">
                                {isRefreshing ? <Spinner /> : <RefreshCw />}
                                <span className="hidden sm:ml-2 sm:inline">
                                    {isRefreshing ? 'Refreshing...' : 'Refresh'}
                                </span>
                            </Button>
                            <Button
                                onClick={() => setAutoRefresh(!autoRefresh)}
                                variant={autoRefresh ? 'default' : 'outline'}
                                size="sm"
                            >
                                {autoRefresh ? (
                                    <>
                                        <Spinner />
                                        <span className="hidden sm:ml-2 sm:inline">Auto-refresh On</span>
                                    </>
                                ) : (
                                    <>
                                        <Clock />
                                        <span className="hidden sm:ml-2 sm:inline">Enable Auto-refresh</span>
                                    </>
                                )}
                            </Button>
                            <Button
                                onClick={() => exportToCSV()}
                                variant="outline"
                                disabled={isExporting || combinedFilteredAndSortedLogs.length === 0}
                                size="sm"
                            >
                                {isExporting ? (
                                    <>
                                        <Spinner />
                                        <span className="hidden sm:ml-2 sm:inline">Exporting...</span>
                                    </>
                                ) : (
                                    <>
                                        <Download />
                                        <span className="hidden sm:ml-2 sm:inline">Export CSV</span>
                                    </>
                                )}
                            </Button>
                        </div>
                    }
                />

                <>
                    {/* Summary Statistics */}
                    <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 sm:gap-4 lg:grid-cols-4">
                        {[
                            {
                                label: 'Total Logins',
                                value: statistics.total_logins?.toLocaleString() || '0',
                                icon: Activity,
                            },
                            {
                                label: 'Success Rate',
                                value: statistics.total_logins > 0 ? `${successRate}%` : '0%',
                                icon: Shield,
                            },
                            {
                                label: "Today's Logins",
                                value: statistics.today_logins?.toString() || '0',
                                icon: CalendarIcon,
                            },
                            {
                                label: 'Unique Users',
                                value: statistics.unique_users?.toString() || '0',
                                icon: User,
                            },
                        ].map(({ label, value, icon: Icon }) => (
                            <Card key={label} className="shadow-sm">
                                <CardContent className="p-3 sm:p-4">
                                    <div className="flex items-center justify-between">
                                        <div>
                                            <p className="text-muted-foreground text-xs font-medium sm:text-sm">
                                                {label}
                                            </p>
                                            <p className="text-xl font-bold sm:text-2xl">{value}</p>
                                        </div>
                                        <div className="text-primary rounded-full p-1.5 sm:p-2">
                                            <Icon />
                                        </div>
                                    </div>
                                </CardContent>
                            </Card>
                        ))}
                    </div>

                    {/* Login Activity Trend */}
                    <Card>
                        <CardHeader>
                            <CardTitle className="flex items-center gap-2">
                                <TrendingUp />
                                Login Activity Trend
                            </CardTitle>
                        </CardHeader>
                        <CardContent>
                            <div className="grid gap-4 md:grid-cols-3">
                                <div className="flex flex-col gap-2">
                                    <p className="text-muted-foreground text-xs sm:text-sm">This Week</p>
                                    <div className="flex items-baseline gap-2">
                                        <p className="text-xl font-bold sm:text-2xl">
                                            {statistics.this_week_logins?.toLocaleString() || '0'}
                                        </p>
                                        <Badge variant="secondary" className="text-xs">
                                            Logins
                                        </Badge>
                                    </div>
                                </div>
                                <div className="flex flex-col gap-2">
                                    <p className="text-muted-foreground text-xs sm:text-sm">This Month</p>
                                    <div className="flex items-baseline gap-2">
                                        <p className="text-xl font-bold sm:text-2xl">
                                            {statistics.this_month_logins?.toLocaleString() || '0'}
                                        </p>
                                        <Badge variant="secondary" className="text-xs">
                                            Logins
                                        </Badge>
                                    </div>
                                </div>
                                <div className="flex flex-col gap-2">
                                    <p className="text-muted-foreground text-xs sm:text-sm">Success Rate</p>
                                    <div className="flex items-baseline gap-2">
                                        <p className="text-xl font-bold sm:text-2xl">{successRate}%</p>
                                        <Badge
                                            variant={successRate >= 90 ? 'default' : 'destructive'}
                                            className="text-xs"
                                        >
                                            {successRate >= 90 ? 'Healthy' : 'Review'}
                                        </Badge>
                                    </div>
                                </div>
                            </div>
                        </CardContent>
                    </Card>
                </>

                <Card>
                    <CardContent className="flex flex-col gap-4 p-6">
                        {/* Search Bar and Main Actions */}
                        <div className="flex flex-col gap-3 sm:flex-row">
                            <div className="relative flex-1">
                                <Search className="text-muted-foreground absolute top-1/2 left-3 -translate-y-1/2" />
                                <Input
                                    placeholder="Search by name, email, IP, location..."
                                    value={searchTerm}
                                    onChange={(e) => setSearchTerm(e.target.value)}
                                    className="pl-10"
                                />
                                {searchTerm && (
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        onClick={() => setSearchTerm('')}
                                        className="absolute top-1/2 right-2 h-6 w-6 -translate-y-1/2 p-0"
                                    >
                                        <X />
                                    </Button>
                                )}
                            </div>
                            <div className="flex gap-2">
                                <Button
                                    variant="outline"
                                    onClick={() => setShowAdvancedFilters(!showAdvancedFilters)}
                                    size="sm"
                                    className="whitespace-nowrap"
                                >
                                    <Filter data-icon="inline-start" />
                                    Filters
                                    <ChevronDown
                                        className={`ml-2 transition-transform ${showAdvancedFilters ? 'rotate-180' : ''}`}
                                    />
                                </Button>
                                {hasActiveFilters && (
                                    <Button variant="outline" onClick={clearAllFilters} size="sm">
                                        <X />
                                        Clear
                                    </Button>
                                )}
                            </div>
                        </div>

                        {/* Advanced Filters */}
                        {showAdvancedFilters && (
                            <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
                                <Select
                                    value={selectedCategory}
                                    onValueChange={(v) => setSelectedCategory(v as 'all' | 'recent' | 'suspicious')}
                                >
                                    <SelectTrigger className="w-full">
                                        <SelectValue placeholder="Category">
                                            {() => categoryLabels[selectedCategory]}
                                        </SelectValue>
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectGroup>
                                            <SelectItem value="all">All Categories</SelectItem>
                                            <SelectItem value="recent">Recent</SelectItem>
                                            <SelectItem value="suspicious">Suspicious</SelectItem>
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>

                                <Select value={selectedStatus} onValueChange={(v) => v && setSelectedStatus(v)}>
                                    <SelectTrigger className="w-full">
                                        <SelectValue placeholder="Status">
                                            {() => statusLabels[selectedStatus]}
                                        </SelectValue>
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectGroup>
                                            <SelectItem value="all">All Statuses</SelectItem>
                                            <SelectItem value="success">Success</SelectItem>
                                            <SelectItem value="failed">Failed</SelectItem>
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>

                                <Select value={selectedRole} onValueChange={(v) => v && setSelectedRole(v)}>
                                    <SelectTrigger className="w-full">
                                        <SelectValue placeholder="Role">
                                            {() =>
                                                selectedRole === 'all'
                                                    ? 'All Roles'
                                                    : selectedRole.replace('_', ' ').toUpperCase()
                                            }
                                        </SelectValue>
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectGroup>
                                            <SelectItem value="all">All Roles</SelectItem>
                                            {getUniqueRoles.map((r) => (
                                                <SelectItem key={r} value={r}>
                                                    {r.replace('_', ' ').toUpperCase()}
                                                </SelectItem>
                                            ))}
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>

                                <Select value={selectedDeviceType} onValueChange={(v) => v && setSelectedDeviceType(v)}>
                                    <SelectTrigger className="w-full">
                                        <SelectValue placeholder="Device">
                                            {() =>
                                                selectedDeviceType === 'all'
                                                    ? 'All Devices'
                                                    : selectedDeviceType.charAt(0).toUpperCase() +
                                                      selectedDeviceType.slice(1)
                                            }
                                        </SelectValue>
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectGroup>
                                            <SelectItem value="all">All Devices</SelectItem>
                                            {getUniqueDeviceTypes.map((d) => (
                                                <SelectItem key={d} value={d}>
                                                    {d.charAt(0).toUpperCase() + d.slice(1)}
                                                </SelectItem>
                                            ))}
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>

                                <Select value={selectedBrowser} onValueChange={(v) => v && setSelectedBrowser(v)}>
                                    <SelectTrigger className="w-full">
                                        <SelectValue placeholder="Browser">
                                            {() => (selectedBrowser === 'all' ? 'All Browsers' : selectedBrowser)}
                                        </SelectValue>
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectGroup>
                                            <SelectItem value="all">All Browsers</SelectItem>
                                            {getUniqueBrowsers.map((b) => (
                                                <SelectItem key={b} value={b}>
                                                    {b}
                                                </SelectItem>
                                            ))}
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>

                                <Popover>
                                    <PopoverTrigger
                                        render={
                                            <Button
                                                variant="outline"
                                                className={cn(
                                                    'justify-start text-left font-normal',
                                                    !dateRange && 'text-muted-foreground',
                                                )}
                                            />
                                        }
                                    >
                                        <CalendarIcon data-icon="inline-start" />
                                        {dateRange?.from ? (
                                            dateRange.to ? (
                                                <>
                                                    <span className="hidden sm:inline">
                                                        {format(dateRange.from, 'MMM dd')} -{' '}
                                                        {format(dateRange.to, 'MMM dd')}
                                                    </span>
                                                    <span className="sm:hidden">
                                                        {format(dateRange.from, 'M/d')} - {format(dateRange.to, 'M/d')}
                                                    </span>
                                                </>
                                            ) : (
                                                <>
                                                    <span className="hidden sm:inline">
                                                        {format(dateRange.from, 'MMM dd, y')}
                                                    </span>
                                                    <span className="sm:hidden">
                                                        {format(dateRange.from, 'M/d/yy')}
                                                    </span>
                                                </>
                                            )
                                        ) : (
                                            <span>Date Range</span>
                                        )}
                                    </PopoverTrigger>
                                    <PopoverContent className="w-auto p-0" align="start">
                                        <div className="border-b p-3">
                                            <div className="flex flex-wrap gap-2">
                                                <Button
                                                    variant="ghost"
                                                    size="sm"
                                                    onClick={() => setDateRangePreset('today')}
                                                >
                                                    Today
                                                </Button>
                                                <Button
                                                    variant="ghost"
                                                    size="sm"
                                                    onClick={() => setDateRangePreset('last7days')}
                                                >
                                                    Last 7 Days
                                                </Button>
                                                <Button
                                                    variant="ghost"
                                                    size="sm"
                                                    onClick={() => setDateRangePreset('last30days')}
                                                >
                                                    Last 30 Days
                                                </Button>
                                            </div>
                                        </div>
                                        <Calendar
                                            autoFocus
                                            mode="range"
                                            defaultMonth={dateRange?.from}
                                            selected={dateRange}
                                            onSelect={setDateRange}
                                            numberOfMonths={2}
                                        />
                                    </PopoverContent>
                                </Popover>
                            </div>
                        )}

                        {/* Active Filters Display */}
                        {hasActiveFilters && (
                            <div className="flex flex-wrap gap-2">
                                {selectedCategory !== 'all' && (
                                    <Badge variant="secondary" className="gap-1">
                                        {selectedCategory.charAt(0).toUpperCase() + selectedCategory.slice(1)}
                                        <X
                                            className="h-3 w-3 cursor-pointer"
                                            onClick={() => setSelectedCategory('all')}
                                        />
                                    </Badge>
                                )}
                                {searchTerm && (
                                    <Badge variant="secondary" className="gap-1">
                                        "{searchTerm}"
                                        <X className="h-3 w-3 cursor-pointer" onClick={() => setSearchTerm('')} />
                                    </Badge>
                                )}
                                {selectedRole !== 'all' && (
                                    <Badge variant="secondary" className="gap-1">
                                        {selectedRole.replace('_', ' ').toUpperCase()}
                                        <X className="h-3 w-3 cursor-pointer" onClick={() => setSelectedRole('all')} />
                                    </Badge>
                                )}
                                {selectedStatus !== 'all' && (
                                    <Badge variant="secondary" className="gap-1">
                                        {selectedStatus.charAt(0).toUpperCase() + selectedStatus.slice(1)}
                                        <X
                                            className="h-3 w-3 cursor-pointer"
                                            onClick={() => setSelectedStatus('all')}
                                        />
                                    </Badge>
                                )}
                                {selectedDeviceType !== 'all' && (
                                    <Badge variant="secondary" className="gap-1">
                                        {selectedDeviceType.charAt(0).toUpperCase() + selectedDeviceType.slice(1)}
                                        <X
                                            className="h-3 w-3 cursor-pointer"
                                            onClick={() => setSelectedDeviceType('all')}
                                        />
                                    </Badge>
                                )}
                                {selectedBrowser !== 'all' && (
                                    <Badge variant="secondary" className="gap-1">
                                        {selectedBrowser}
                                        <X
                                            className="h-3 w-3 cursor-pointer"
                                            onClick={() => setSelectedBrowser('all')}
                                        />
                                    </Badge>
                                )}
                                {(dateRange?.from || dateRange?.to) && (
                                    <Badge variant="secondary" className="gap-1">
                                        {dateRange.from?.toLocaleDateString()} - {dateRange.to?.toLocaleDateString()}
                                        <X className="h-3 w-3 cursor-pointer" onClick={() => setDateRange(undefined)} />
                                    </Badge>
                                )}
                            </div>
                        )}

                        {/* Bulk Actions Bar */}
                        {selectedLogs.size > 0 && (
                            <div className="bg-muted/50 flex flex-col gap-3 rounded-lg border p-3 sm:flex-row sm:items-center sm:justify-between">
                                <div className="flex items-center gap-2">
                                    <Badge variant="default">{selectedLogs.size} selected</Badge>
                                    <Button variant="ghost" size="sm" onClick={() => toggleSelectAll()}>
                                        Clear selection
                                    </Button>
                                </div>
                                <div className="flex gap-2">
                                    <Button
                                        variant="outline"
                                        size="sm"
                                        onClick={() => exportToCSV()}
                                        disabled={isExporting}
                                    >
                                        <Download />
                                        Export Selected
                                    </Button>
                                </div>
                            </div>
                        )}
                    </CardContent>
                </Card>

                <div className="flex-1">
                    <Card>
                        {/* Mobile Card View */}
                        <div className="md:hidden">
                            <CardContent className="flex flex-col gap-4 p-4">
                                {loading ? (
                                    Array.from({ length: 3 }).map((_, i) => (
                                        <Card key={`mobile-skeleton-${i}`}>
                                            <CardContent className="flex flex-col gap-3 p-4">
                                                <div className="flex items-center justify-between">
                                                    <Skeleton className="h-6 w-24" />
                                                    <Skeleton className="h-6 w-16" />
                                                </div>
                                                <Skeleton className="h-4 w-full" />
                                                <Skeleton className="h-4 w-3/4" />
                                                <div className="flex gap-2">
                                                    <Skeleton className="h-6 w-20" />
                                                    <Skeleton className="h-6 w-20" />
                                                </div>
                                            </CardContent>
                                        </Card>
                                    ))
                                ) : paginatedCombinedLogs.length > 0 ? (
                                    paginatedCombinedLogs.map((log) => (
                                        <Card
                                            key={`mobile-${log.category}-${log.id}`}
                                            className={
                                                log.category === 'suspicious' ? 'border-destructive/50' : undefined
                                            }
                                        >
                                            <CardContent className="flex flex-col gap-3 p-4">
                                                <div className="flex items-center justify-between">
                                                    {log.category === 'suspicious' ? (
                                                        <Badge
                                                            variant="destructive"
                                                            className="flex items-center gap-1 text-xs"
                                                        >
                                                            <AlertTriangle />
                                                            Suspicious
                                                        </Badge>
                                                    ) : (
                                                        <Badge variant="secondary" className="text-xs">
                                                            Recent
                                                        </Badge>
                                                    )}
                                                    {getStatusBadge(log.successful)}
                                                </div>
                                                <div>
                                                    <p className="font-medium">{log.user?.name || 'Unknown User'}</p>
                                                    <p className="text-muted-foreground text-sm">
                                                        {log.user?.email || 'Unknown Email'}
                                                    </p>
                                                </div>
                                                <div className="flex items-center gap-2">
                                                    <span className="text-muted-foreground text-xs">Role:</span>
                                                    {getRoleBadge(log.user?.primary_role)}
                                                </div>
                                                <div className="grid grid-cols-2 gap-2 text-sm">
                                                    <div>
                                                        <p className="text-muted-foreground text-xs">IP Address</p>
                                                        <p className="font-mono">{log.ip_address}</p>
                                                    </div>
                                                    <div>
                                                        <p className="text-muted-foreground text-xs">Device</p>
                                                        <div className="flex items-center gap-1">
                                                            {getDeviceIcon(log.device_type)}
                                                            <span className="text-xs sm:text-sm">
                                                                {log.device_type || 'Unknown'}
                                                            </span>
                                                        </div>
                                                    </div>
                                                </div>
                                                <div className="flex items-center justify-between">
                                                    <span className="text-muted-foreground text-xs">
                                                        {formatDateTime(log.login_at)}
                                                    </span>
                                                    <DropdownMenu>
                                                        <DropdownMenuTrigger
                                                            render={<Button variant="ghost" size="icon" />}
                                                        >
                                                            <MoreVertical />
                                                        </DropdownMenuTrigger>
                                                        <DropdownMenuContent align="end">
                                                            <DropdownMenuGroup>
                                                                <DropdownMenuItem
                                                                    onClick={() => handleViewDetails(log, log.category)}
                                                                >
                                                                    <Eye className="h-4 w-4" />
                                                                    View Details
                                                                </DropdownMenuItem>
                                                                <DropdownMenuItem
                                                                    onClick={() => {
                                                                        void navigator.clipboard.writeText(
                                                                            log.ip_address,
                                                                        );
                                                                        toast.add({
                                                                            type: 'success',
                                                                            title: 'IP copied',
                                                                        });
                                                                    }}
                                                                >
                                                                    <Globe className="h-4 w-4" />
                                                                    Copy IP
                                                                </DropdownMenuItem>
                                                            </DropdownMenuGroup>
                                                        </DropdownMenuContent>
                                                    </DropdownMenu>
                                                </div>
                                            </CardContent>
                                        </Card>
                                    ))
                                ) : (
                                    <Empty>
                                        <EmptyHeader>
                                            <EmptyMedia variant="icon">
                                                <Shield className="h-6 w-6" />
                                            </EmptyMedia>
                                            <EmptyTitle>No login activities found</EmptyTitle>
                                            <EmptyDescription>
                                                {hasActiveFilters
                                                    ? 'No activities match your current filters.'
                                                    : 'No login activities have been recorded yet.'}
                                            </EmptyDescription>
                                        </EmptyHeader>
                                    </Empty>
                                )}
                            </CardContent>
                        </div>

                        {/* Desktop Table View */}
                        <CardContent className="hidden p-0 md:block">
                            <div className="overflow-x-auto">
                                <Table className="min-w-250">
                                    <TableHeader>
                                        <TableRow>
                                            <TableHead className="w-12 pl-6">
                                                <Checkbox
                                                    checked={
                                                        selectedLogs.size === paginatedCombinedLogs.length &&
                                                        paginatedCombinedLogs.length > 0
                                                    }
                                                    onCheckedChange={toggleSelectAll}
                                                    aria-label="Select all"
                                                />
                                            </TableHead>
                                            <TableHead className="w-24">Category</TableHead>
                                            <TableHead className="min-w-45">User/Email</TableHead>
                                            <TableHead className="w-28">Role</TableHead>
                                            <TableHead className="w-20">2FA</TableHead>
                                            <TableHead className="w-20">Status</TableHead>
                                            <TableHead className="min-w-35">IP Address</TableHead>
                                            <TableHead className="w-24">Device</TableHead>
                                            <TableHead className="w-24">Browser</TableHead>
                                            <TableHead className="min-w-37.5">Time</TableHead>
                                            <TableHead className="w-20">Session</TableHead>
                                            <TableHead className="w-12 pr-6">Actions</TableHead>
                                        </TableRow>
                                    </TableHeader>
                                    <TableBody>
                                        {loading ? (
                                            Array.from({ length: 5 }).map((_, i) => (
                                                <TableRow key={`skeleton-${i}`}>
                                                    {Array.from({ length: 12 }).map((_, j) => (
                                                        <TableCell
                                                            key={j}
                                                            className={j === 0 ? 'pl-6' : j === 11 ? 'pr-6' : undefined}
                                                        >
                                                            <Skeleton className="h-4 w-20" />
                                                        </TableCell>
                                                    ))}
                                                </TableRow>
                                            ))
                                        ) : paginatedCombinedLogs.length > 0 ? (
                                            paginatedCombinedLogs.map((log) => (
                                                <TableRow
                                                    key={`${log.category}-${log.id}`}
                                                    className={
                                                        log.category === 'suspicious' ? 'bg-destructive/5' : undefined
                                                    }
                                                >
                                                    <TableCell className="pl-6">
                                                        <Checkbox
                                                            checked={selectedLogs.has(log.id)}
                                                            onCheckedChange={() => toggleLogSelection(log.id)}
                                                            aria-label={`Select log ${log.id}`}
                                                        />
                                                    </TableCell>
                                                    <TableCell>
                                                        {log.category === 'suspicious' ? (
                                                            <Badge
                                                                variant="destructive"
                                                                className="flex items-center gap-1 text-xs"
                                                            >
                                                                <AlertTriangle />
                                                                Suspicious
                                                            </Badge>
                                                        ) : (
                                                            <Badge variant="secondary" className="text-xs">
                                                                Recent
                                                            </Badge>
                                                        )}
                                                    </TableCell>
                                                    <TableCell>
                                                        <div className="flex max-w-45 flex-col gap-1">
                                                            <div
                                                                className="truncate font-medium"
                                                                title={log.user?.name || 'Unknown User'}
                                                            >
                                                                {highlightSearchTerm(
                                                                    log.user?.name || 'Unknown User',
                                                                    debouncedSearchTerm,
                                                                )}
                                                            </div>
                                                            <div
                                                                className="text-muted-foreground truncate text-sm"
                                                                title={log.user?.email || 'Unknown Email'}
                                                            >
                                                                {highlightSearchTerm(
                                                                    log.user?.email || 'Unknown Email',
                                                                    debouncedSearchTerm,
                                                                )}
                                                            </div>
                                                        </div>
                                                    </TableCell>
                                                    <TableCell>{getRoleBadge(log.user?.primary_role)}</TableCell>
                                                    <TableCell>
                                                        {log.user?.two_factor_enabled ? (
                                                            <Badge className="bg-primary/20 text-primary dark:bg-primary/20/20 dark:text-primary border border-green-200 px-2 py-1 text-xs dark:border-green-800/30">
                                                                <QrCode className="mr-1 h-3 w-3" />
                                                                Enabled
                                                            </Badge>
                                                        ) : (
                                                            <Badge className="border-border bg-muted text-foreground dark:border-border dark:bg-muted/50 dark:text-muted-foreground border px-2 py-1 text-xs">
                                                                Disabled
                                                            </Badge>
                                                        )}
                                                    </TableCell>
                                                    <TableCell>{getStatusBadge(log.successful)}</TableCell>
                                                    <TableCell>
                                                        <div className="max-w-35">
                                                            <div className="flex items-center gap-2">
                                                                <Globe />
                                                                <span
                                                                    className="truncate font-mono text-sm"
                                                                    title={log.ip_address}
                                                                >
                                                                    {highlightSearchTerm(
                                                                        log.ip_address,
                                                                        debouncedSearchTerm,
                                                                    )}
                                                                </span>
                                                            </div>
                                                            {log.location && (
                                                                <div className="mt-1 flex items-center gap-1">
                                                                    <MapPin className="text-muted-foreground h-3 w-3 shrink-0" />
                                                                    <span
                                                                        className="text-muted-foreground truncate text-xs"
                                                                        title={log.location}
                                                                    >
                                                                        {highlightSearchTerm(
                                                                            log.location,
                                                                            debouncedSearchTerm,
                                                                        )}
                                                                    </span>
                                                                </div>
                                                            )}
                                                        </div>
                                                    </TableCell>
                                                    <TableCell>
                                                        <div className="flex items-center gap-2">
                                                            {getDeviceIcon(log.device_type)}
                                                            <div className="flex max-w-20 flex-col gap-1">
                                                                <div className="truncate text-sm">
                                                                    {log.device_type || 'Unknown'}
                                                                </div>
                                                                {log.platform && (
                                                                    <div
                                                                        className="text-muted-foreground truncate text-xs"
                                                                        title={log.platform}
                                                                    >
                                                                        {highlightSearchTerm(
                                                                            log.platform,
                                                                            debouncedSearchTerm,
                                                                        )}
                                                                    </div>
                                                                )}
                                                            </div>
                                                        </div>
                                                    </TableCell>
                                                    <TableCell>
                                                        <div
                                                            className="max-w-25 truncate text-sm"
                                                            title={log.browser || 'Unknown'}
                                                        >
                                                            {highlightSearchTerm(
                                                                log.browser || 'Unknown',
                                                                debouncedSearchTerm,
                                                            )}
                                                        </div>
                                                    </TableCell>
                                                    <TableCell>
                                                        <div className="flex items-center gap-2">
                                                            <Clock />
                                                            <span className="text-sm text-nowrap">
                                                                {formatDateTime(log.login_at)}
                                                            </span>
                                                        </div>
                                                    </TableCell>
                                                    <TableCell>
                                                        {log.category === 'recent' ? (
                                                            <Badge variant={log.logout_at ? 'secondary' : 'default'}>
                                                                {getSessionDuration(log.login_at, log.logout_at)}
                                                            </Badge>
                                                        ) : (
                                                            <span className="text-muted-foreground text-sm">-</span>
                                                        )}
                                                    </TableCell>
                                                    <TableCell className="pr-6">
                                                        <DropdownMenu>
                                                            <DropdownMenuTrigger
                                                                render={<Button variant="ghost" size="icon" />}
                                                            >
                                                                <MoreVertical />
                                                                <span className="sr-only">Open menu</span>
                                                            </DropdownMenuTrigger>
                                                            <DropdownMenuContent align="end">
                                                                <DropdownMenuGroup>
                                                                    <DropdownMenuLabel>Actions</DropdownMenuLabel>
                                                                    <DropdownMenuItem
                                                                        onClick={() =>
                                                                            handleViewDetails(log, log.category)
                                                                        }
                                                                    >
                                                                        <Eye className="h-4 w-4" />
                                                                        View Details
                                                                    </DropdownMenuItem>
                                                                </DropdownMenuGroup>
                                                                <DropdownMenuSeparator />
                                                                <DropdownMenuGroup>
                                                                    <DropdownMenuItem
                                                                        onClick={() => {
                                                                            void navigator.clipboard.writeText(
                                                                                log.ip_address,
                                                                            );
                                                                            toast.add({
                                                                                type: 'success',
                                                                                title: 'IP Address copied',
                                                                                description: log.ip_address,
                                                                            });
                                                                        }}
                                                                    >
                                                                        <Globe className="h-4 w-4" />
                                                                        Copy IP Address
                                                                    </DropdownMenuItem>
                                                                </DropdownMenuGroup>
                                                                {log.category === 'suspicious' && (
                                                                    <>
                                                                        <DropdownMenuSeparator />
                                                                        <DropdownMenuGroup>
                                                                            <DropdownMenuItem
                                                                                variant="destructive"
                                                                                onClick={() =>
                                                                                    handleBlockIpClick(log.ip_address)
                                                                                }
                                                                            >
                                                                                <ShieldBan />
                                                                                Block IP Address
                                                                            </DropdownMenuItem>
                                                                        </DropdownMenuGroup>
                                                                    </>
                                                                )}
                                                            </DropdownMenuContent>
                                                        </DropdownMenu>
                                                    </TableCell>
                                                </TableRow>
                                            ))
                                        ) : (
                                            <TableRow>
                                                <TableCell colSpan={12} className="h-96">
                                                    <Empty>
                                                        <EmptyHeader>
                                                            <EmptyMedia variant="icon">
                                                                <Shield className="h-6 w-6" />
                                                            </EmptyMedia>
                                                            <EmptyTitle>No login activities found</EmptyTitle>
                                                            <EmptyDescription>
                                                                {hasActiveFilters
                                                                    ? 'No activities match your current filters. Try adjusting your search criteria.'
                                                                    : 'No login activities have been recorded yet.'}
                                                            </EmptyDescription>
                                                        </EmptyHeader>
                                                    </Empty>
                                                </TableCell>
                                            </TableRow>
                                        )}
                                    </TableBody>
                                </Table>
                            </div>
                        </CardContent>

                        {paginatedCombinedLogs.length > 0 && (
                            <CardFooter className="justify-end">
                                <div className="flex w-full flex-wrap items-center justify-between gap-4">
                                    <Field orientation="horizontal" className="w-fit">
                                        <FieldLabel htmlFor="login-logs-rows-per-page">Rows per page</FieldLabel>
                                        <Select
                                            items={pageSizeItems}
                                            value={String(pageSize)}
                                            onValueChange={(value) => {
                                                if (value !== null) handlePageSizeChange(Number(value));
                                            }}
                                        >
                                            <SelectTrigger className="w-20" id="login-logs-rows-per-page">
                                                <SelectValue />
                                            </SelectTrigger>
                                            <SelectContent align="start">
                                                <SelectGroup>
                                                    {pageSizeItems.map(({ value, label }) => (
                                                        <SelectItem key={value} value={value}>
                                                            {label}
                                                        </SelectItem>
                                                    ))}
                                                </SelectGroup>
                                            </SelectContent>
                                        </Select>
                                    </Field>
                                    <Pagination className="mx-0 w-auto">
                                        <PaginationContent>
                                            <PaginationItem>
                                                <PaginationPrevious
                                                    href={canGoPrevious ? '#' : undefined}
                                                    aria-disabled={!canGoPrevious || undefined}
                                                    tabIndex={canGoPrevious ? undefined : -1}
                                                    className="aria-disabled:pointer-events-none aria-disabled:opacity-50"
                                                    onClick={(event) => {
                                                        event.preventDefault();
                                                        if (canGoPrevious) setCombinedPage(combinedPage - 1);
                                                    }}
                                                />
                                            </PaginationItem>
                                            <PaginationItem>
                                                <PaginationNext
                                                    href={canGoNext ? '#' : undefined}
                                                    aria-disabled={!canGoNext || undefined}
                                                    tabIndex={canGoNext ? undefined : -1}
                                                    className="aria-disabled:pointer-events-none aria-disabled:opacity-50"
                                                    onClick={(event) => {
                                                        event.preventDefault();
                                                        if (canGoNext) setCombinedPage(combinedPage + 1);
                                                    }}
                                                />
                                            </PaginationItem>
                                        </PaginationContent>
                                    </Pagination>
                                </div>
                            </CardFooter>
                        )}
                    </Card>
                </div>

                {selectedLog && (
                    <Sheet open={isDetailsDialogOpen} onOpenChange={setIsDetailsDialogOpen}>
                        <SheetContent className="flex w-full flex-col overflow-x-hidden sm:max-w-175" side="right">
                            <SheetHeader className="flex flex-col gap-2 pr-8">
                                <SheetTitle>Login Details</SheetTitle>
                                <SheetDescription>
                                    Login ID: #{selectedLog.id} • {formatDetailsDateTime(selectedLog.login_at)}
                                </SheetDescription>
                                {selectedLogCategory === 'suspicious' && (
                                    <Badge variant="destructive" className="mt-1 flex w-fit items-center gap-1">
                                        <AlertTriangle />
                                        Suspicious
                                    </Badge>
                                )}
                            </SheetHeader>

                            <div className="flex min-h-0 flex-1 flex-col gap-6 overflow-x-hidden overflow-y-auto py-6 pr-1">
                                {/* Status Overview */}
                                <div className="flex flex-col gap-4">
                                    <div className="grid gap-4 sm:grid-cols-2">
                                        <div className="flex items-start gap-3">
                                            {selectedLog.successful ? <CheckCircle2 /> : <XCircle />}
                                            <div className="flex flex-col gap-1">
                                                <p className="text-sm font-medium">Status</p>
                                                <Badge variant={selectedLog.successful ? 'default' : 'destructive'}>
                                                    {selectedLog.successful ? 'Successful Login' : 'Failed Login'}
                                                </Badge>
                                            </div>
                                        </div>
                                        <div className="flex items-start gap-3">
                                            <Clock />
                                            <div className="flex flex-col gap-1">
                                                <p className="text-sm font-medium">Session Duration</p>
                                                <p className="text-muted-foreground text-sm">
                                                    {getDetailsSessionDuration(
                                                        selectedLog.login_at,
                                                        selectedLog.logout_at,
                                                    )}
                                                </p>
                                            </div>
                                        </div>
                                    </div>
                                </div>

                                <Separator />

                                {/* User Information */}
                                <div className="flex flex-col gap-4">
                                    <div className="flex items-center gap-2">
                                        <User />
                                        <h3 className="text-sm font-semibold">User Information</h3>
                                    </div>
                                    <div className="flex flex-col gap-3">
                                        <div className="grid gap-3 sm:grid-cols-2">
                                            <div>
                                                <p className="text-muted-foreground text-xs">Name</p>
                                                <p className="mt-1 font-medium">
                                                    {selectedLog.user?.name || 'Unknown User'}
                                                </p>
                                            </div>
                                            <div>
                                                <p className="text-muted-foreground text-xs">Email</p>
                                                <p className="mt-1 font-medium break-all">
                                                    {selectedLog.user?.email || 'Unknown Email'}
                                                </p>
                                            </div>
                                        </div>
                                        <div className="grid gap-3 sm:grid-cols-2">
                                            <div>
                                                <p className="text-muted-foreground text-xs">Role</p>
                                                <Badge variant="secondary" className="mt-1">
                                                    {getRoleDisplayName(selectedLog.user?.primary_role)}
                                                </Badge>
                                            </div>
                                            <div>
                                                <p className="text-muted-foreground text-xs">
                                                    Two-Factor Authentication
                                                </p>
                                                <div className="mt-1 flex items-center gap-2">
                                                    {selectedLog.user?.two_factor_enabled ? (
                                                        <>
                                                            <ShieldCheck />
                                                            <Badge variant="default" className="text-xs">
                                                                Enabled
                                                            </Badge>
                                                        </>
                                                    ) : (
                                                        <>
                                                            <LockOpen />
                                                            <Badge variant="secondary" className="text-xs">
                                                                Disabled
                                                            </Badge>
                                                        </>
                                                    )}
                                                </div>
                                            </div>
                                        </div>
                                    </div>
                                </div>

                                <Separator />

                                {/* Network & Location */}
                                <div className="flex flex-col gap-4">
                                    <div className="flex items-center gap-2">
                                        <Globe />
                                        <h3 className="text-sm font-semibold">Network & Location</h3>
                                    </div>
                                    <div className="grid gap-3 sm:grid-cols-2">
                                        <div>
                                            <p className="text-muted-foreground text-xs">IP Address</p>
                                            <div className="mt-1 flex items-center gap-2">
                                                <Globe />
                                                <code className="bg-muted rounded px-2 py-1 font-mono text-sm break-all">
                                                    {selectedLog.ip_address}
                                                </code>
                                            </div>
                                        </div>
                                        <div>
                                            <p className="text-muted-foreground text-xs">Location</p>
                                            <div className="mt-1 flex items-center gap-2">
                                                <MapPin />
                                                <p className="text-sm">{selectedLog.location || 'Unknown'}</p>
                                            </div>
                                        </div>
                                    </div>
                                </div>

                                <Separator />

                                {/* Device & Browser Information */}
                                <div className="flex flex-col gap-4">
                                    <div className="flex items-center gap-2">
                                        <DeviceIcon className="text-muted-foreground" />
                                        <h3 className="text-sm font-semibold">Device & Browser</h3>
                                    </div>
                                    <div className="flex flex-col gap-3">
                                        <div className="grid gap-3 sm:grid-cols-3">
                                            <div>
                                                <p className="text-muted-foreground text-xs">Device Type</p>
                                                <div className="mt-1 flex items-center gap-2">
                                                    <DeviceIcon className="text-muted-foreground" />
                                                    <p className="text-sm capitalize">
                                                        {selectedLog.device_type || 'Unknown'}
                                                    </p>
                                                </div>
                                            </div>
                                            <div>
                                                <p className="text-muted-foreground text-xs">Browser</p>
                                                <p className="mt-1 text-sm">{selectedLog.browser || 'Unknown'}</p>
                                            </div>
                                            <div>
                                                <p className="text-muted-foreground text-xs">Platform</p>
                                                <p className="mt-1 text-sm">{selectedLog.platform || 'Unknown'}</p>
                                            </div>
                                        </div>
                                        {selectedLog.user_agent && (
                                            <div>
                                                <p className="text-muted-foreground text-xs">User Agent</p>
                                                <p className="text-muted-foreground mt-1 font-mono text-xs break-all">
                                                    {selectedLog.user_agent}
                                                </p>
                                            </div>
                                        )}
                                    </div>
                                </div>

                                <Separator />

                                {/* Timeline */}
                                <div className="flex flex-col gap-4">
                                    <div className="flex items-center gap-2">
                                        <CalendarGlyph />
                                        <h3 className="text-sm font-semibold">Session Timeline</h3>
                                    </div>
                                    <div className="flex flex-col gap-3">
                                        <div className="flex items-start gap-3">
                                            <div className="bg-primary/10 dark:bg-primary/20 mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-full">
                                                <Lock />
                                            </div>
                                            <div>
                                                <p className="text-sm font-medium">Login Time</p>
                                                <p className="text-muted-foreground text-sm">
                                                    {formatDetailsDateTime(selectedLog.login_at)}
                                                </p>
                                            </div>
                                        </div>
                                        {selectedLog.logout_at && (
                                            <>
                                                <div className="border-muted ml-4 h-4 border-l-2" />
                                                <div className="flex items-start gap-3">
                                                    <div className="bg-muted mt-0.5 flex h-8 w-8 shrink-0 items-center justify-center rounded-full">
                                                        <LockOpen />
                                                    </div>
                                                    <div>
                                                        <p className="text-sm font-medium">Logout Time</p>
                                                        <p className="text-muted-foreground text-sm">
                                                            {formatDetailsDateTime(selectedLog.logout_at)}
                                                        </p>
                                                    </div>
                                                </div>
                                            </>
                                        )}
                                    </div>
                                </div>

                                {/* Security Information */}
                                {selectedLogCategory === 'suspicious' && (
                                    <>
                                        <Separator />
                                        <div className="flex flex-col gap-4">
                                            <div className="flex items-center gap-2">
                                                <AlertTriangle />
                                                <h3 className="text-sm font-semibold">Security Alert</h3>
                                            </div>
                                            <div className="bg-destructive/10 rounded-lg p-4">
                                                <div className="flex items-start gap-3">
                                                    <AlertTriangle />
                                                    <div>
                                                        <p className="text-destructive font-medium">
                                                            Suspicious Activity Detected
                                                        </p>
                                                        <p className="text-muted-foreground mt-1 text-sm">
                                                            This login attempt has been flagged as suspicious. Please
                                                            review the details carefully and take appropriate action if
                                                            necessary.
                                                        </p>
                                                    </div>
                                                </div>
                                            </div>
                                        </div>
                                    </>
                                )}
                            </div>
                        </SheetContent>
                    </Sheet>
                )}

                <Dialog open={isBlockDialogOpen} onOpenChange={setIsBlockDialogOpen}>
                    <DialogContent className="sm:max-w-125" showCloseButton={false}>
                        <DialogHeader>
                            <DialogTitle>Block IP Address</DialogTitle>
                            <DialogDescription>This will prevent access from this IP address</DialogDescription>
                        </DialogHeader>

                        <div className="flex flex-col gap-6">
                            {/* Warning */}
                            <div className="bg-muted/50 rounded-lg p-4">
                                <div className="flex items-start gap-3">
                                    <AlertTriangle className="text-destructive mt-0.5 shrink-0" />
                                    <p className="text-muted-foreground text-sm">
                                        • You are about to block IP address{' '}
                                        <code className="bg-background rounded px-1.5 py-0.5 font-mono text-sm">
                                            {ipToBlock ?? ''}
                                        </code>
                                        <br />• This action will immediately prevent any access from this IP address
                                    </p>
                                </div>
                            </div>

                            {/* Duration Selection */}
                            <Field>
                                <FieldLabel>Block Duration</FieldLabel>
                                <FieldGroup>
                                    <RadioGroup
                                        value={blockDuration}
                                        onValueChange={(value) => setBlockDuration(value as 'temporary' | 'permanent')}
                                    >
                                        <div className="flex items-center gap-2">
                                            <RadioGroupItem value="permanent" id="block-ip-permanent" />
                                            <Label htmlFor="block-ip-permanent" className="cursor-pointer font-normal">
                                                Permanent{' '}
                                                <span className="text-muted-foreground text-sm">
                                                    — Block indefinitely until manually unblocked
                                                </span>
                                            </Label>
                                        </div>
                                        <div className="flex items-center gap-2">
                                            <RadioGroupItem value="temporary" id="block-ip-temporary" />
                                            <Label htmlFor="block-ip-temporary" className="cursor-pointer font-normal">
                                                Temporary{' '}
                                                <span className="text-muted-foreground text-sm">
                                                    — Block for 30 days
                                                </span>
                                            </Label>
                                        </div>
                                    </RadioGroup>
                                </FieldGroup>
                            </Field>

                            {/* Reason Input */}
                            <Field>
                                <FieldLabel htmlFor="block-ip-reason">Reason (Optional)</FieldLabel>
                                <FieldGroup>
                                    <Textarea
                                        id="block-ip-reason"
                                        placeholder="Enter the reason for blocking this IP address..."
                                        value={blockReason}
                                        onChange={(e) => setBlockReason(e.target.value)}
                                        rows={3}
                                        className="resize-none"
                                        disabled={isBlocking}
                                    />
                                </FieldGroup>
                                <FieldDescription>
                                    This reason will be logged for administrative purposes.
                                </FieldDescription>
                            </Field>
                        </div>

                        <DialogFooter>
                            <Button
                                type="button"
                                variant="outline"
                                onClick={() => setIsBlockDialogOpen(false)}
                                disabled={isBlocking}
                            >
                                Cancel
                            </Button>
                            <Button
                                type="button"
                                variant="destructive"
                                onClick={() => void confirmIpBlock()}
                                disabled={isBlocking}
                            >
                                {isBlocking ? (
                                    <>
                                        <Spinner data-icon="inline-start" />
                                        Blocking...
                                    </>
                                ) : (
                                    <>
                                        <ShieldBan data-icon="inline-start" />
                                        Block IP Address
                                    </>
                                )}
                            </Button>
                        </DialogFooter>
                    </DialogContent>
                </Dialog>
            </div>
        </AppLayout>
    );
}
