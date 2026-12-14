import UserDetailsSheet from '@/components/admin/user-details-sheet';
import UserLoginHistorySheet from '@/components/admin/user-login-history-sheet';
import { HeroCard } from '@/components/hero-card';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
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
import { Field, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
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
import {
    breadcrumbs,
    formatDateTime,
    getLockStatusColor,
    getRoleBadgeColor,
    getRoleDisplayName,
    roleFilterLabels,
    statusFilterLabels,
    useLockedAccounts,
} from '@/hooks/use-locked-accounts';
import AppLayout from '@/layouts/app-layout';
import type { User } from '@/types';
import { Head } from '@inertiajs/react';
import { cn } from 'cn';
import {
    AlertTriangle,
    Clock,
    Copy,
    Download,
    ExternalLink,
    History,
    MoreHorizontal,
    QrCode,
    RefreshCw,
    RotateCcw,
    Search,
    Shield,
    ShieldOff,
    Unlock,
    User as UserIcon,
} from 'lucide-react';
import { toast } from '@/components/ui/toast';

export default function AdminLockedAccounts() {
    const {
        lockedAccounts,
        flash,
        filteredAccounts,
        paginatedAccounts,
        searchQuery,
        setSearchQuery,
        roleFilter,
        setRoleFilter,
        statusFilter,
        setStatusFilter,
        pageIndex,
        setPageIndex,
        pageSize,
        setPageSize,
        pageCount,
        isLoading,
        isRefreshing,
        autoRefresh,
        setAutoRefresh,
        selectedAccounts,
        isExporting,
        isUnlockDialogOpen,
        setIsUnlockDialogOpen,
        isResetDialogOpen,
        setIsResetDialogOpen,
        isProfileDialogOpen,
        setIsProfileDialogOpen,
        isLoginHistoryDialogOpen,
        setIsLoginHistoryDialogOpen,
        selectedUser,
        setSelectedUser,
        hasPermission,
        handleRefresh,
        exportToCSV,
        toggleSelectAll,
        toggleAccountSelection,
        handleBulkUnlock,
        handleBulkResetAttempts,
        handleUnlockAccount,
        handleResetAttempts,
        confirmUnlockAccount,
        confirmResetAttempts,
    } = useLockedAccounts();

    const canManageUsers = hasPermission('manage users');
    const hasActiveFilters = searchQuery || roleFilter !== 'all' || statusFilter !== 'all';
    const viewProfile = (user: User) => {
        setSelectedUser(user);
        setIsProfileDialogOpen(true);
    };
    const viewLoginHistory = (user: User) => {
        setSelectedUser(user);
        setIsLoginHistoryDialogOpen(true);
    };

    const isBusy = isLoading || isRefreshing;

    // Shared dropdown menu items for a user row
    const renderActionMenu = (user: User) => (
        <DropdownMenu>
            <DropdownMenuTrigger render={<Button variant="ghost" size="icon" />}>
                <MoreHorizontal />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
                <DropdownMenuGroup>
                    <DropdownMenuLabel>Actions</DropdownMenuLabel>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    <DropdownMenuItem
                        onClick={() => {
                            void navigator.clipboard.writeText(user.email);
                            toast.add({ type: 'success', title: 'Email copied to clipboard' });
                        }}
                    >
                        <Copy />
                        Copy Email
                    </DropdownMenuItem>
                    <DropdownMenuItem onClick={() => viewProfile(user)}>
                        <ExternalLink />
                        View Profile
                    </DropdownMenuItem>
                    <DropdownMenuItem onClick={() => viewLoginHistory(user)}>
                        <History />
                        Login History
                    </DropdownMenuItem>
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    {user.is_currently_locked && canManageUsers && (
                        <DropdownMenuItem onClick={() => handleUnlockAccount(user)}>
                            <Unlock />
                            Unlock Account
                        </DropdownMenuItem>
                    )}
                    {canManageUsers && (
                        <DropdownMenuItem onClick={() => handleResetAttempts(user)}>
                            <RotateCcw />
                            Reset Attempts
                        </DropdownMenuItem>
                    )}
                </DropdownMenuGroup>
            </DropdownMenuContent>
        </DropdownMenu>
    );

    // Shared 2FA badge
    const render2FABadge = (enabled: boolean, compact = false) => {
        if (enabled) {
            return (
                <Badge
                    className={`bg-success/10 dark:bg-success/20 text-success dark:text-success-foreground border-success/50 dark:border-success/30 border px-2 py-1 text-xs ${compact ? 'dark:bg-success/20 dark:text-success-foreground' : ''}`}
                >
                    <QrCode className="mr-1 h-3 w-3" />
                    Enabled
                </Badge>
            );
        }
        return (
            <Badge
                className={`bg-muted dark:bg-muted/50 text-muted-foreground dark:text-muted-foreground/80 border-muted/50 dark:border-muted/30 border px-2 py-1 text-xs ${compact ? '' : ''}`}
            >
                Disabled
            </Badge>
        );
    };

    // Shared lock time remaining
    const renderTimeRemaining = (user: User) =>
        user.is_currently_locked ? (
            <div className="text-warning flex items-center gap-1">
                <Clock />
                <span>{user.lock_time_remaining ?? '—'}</span>
            </div>
        ) : (
            <span className="text-muted-foreground">Expired</span>
        );

    // Shared failed attempts display
    const renderFailedAttempts = (attempts: number | null | undefined) => (
        <div className="flex items-center gap-2">
            <span className="text-sm font-medium">{attempts || 0}</span>
            {(attempts || 0) >= 3 && <AlertTriangle />}
        </div>
    );

    const canGoPrevious = pageIndex > 0;
    const canGoNext = pageIndex < pageCount - 1;
    const handlePageSizeChange = (size: number) => {
        setPageSize(size);
        setPageIndex(0);
    };
    const pageSizeItems = [
        ...[10, 25, 50, 100, 250].map((size) => ({ value: String(size), label: String(size) })),
        { value: '9999', label: 'All' },
    ];

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Locked Accounts - Admin" />
            <div className="from-background to-muted/20 flex h-full flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={Shield}
                    title="Locked Accounts"
                    description="Manage user accounts that have been locked due to security reasons"
                    actions={
                        <div className="flex flex-wrap items-center gap-2">
                            <Button onClick={handleRefresh} disabled={isRefreshing} variant="outline">
                                {isRefreshing ? (
                                    <Spinner data-icon="inline-start" />
                                ) : (
                                    <RefreshCw data-icon="inline-start" />
                                )}
                                <span className="hidden sm:inline">Refresh</span>
                            </Button>
                            <Button
                                onClick={() => setAutoRefresh(!autoRefresh)}
                                variant={autoRefresh ? 'default' : 'outline'}
                            >
                                <Clock data-icon="inline-start" />
                                <span className="hidden sm:inline">Auto</span>
                            </Button>
                            <Button onClick={exportToCSV} disabled={isExporting} variant="outline">
                                <Download data-icon="inline-start" />
                                <span className="hidden sm:inline">Export</span>
                            </Button>
                            {selectedAccounts.size > 0 && canManageUsers && (
                                <>
                                    <Button onClick={handleBulkUnlock} variant="default">
                                        <Unlock data-icon="inline-start" />
                                        <span className="hidden sm:inline">Unlock ({selectedAccounts.size})</span>
                                        <span className="sm:hidden">{selectedAccounts.size}</span>
                                    </Button>
                                    <Button onClick={handleBulkResetAttempts} variant="outline">
                                        <RotateCcw data-icon="inline-start" />
                                        <span className="hidden sm:inline">Reset ({selectedAccounts.size})</span>
                                    </Button>
                                </>
                            )}
                        </div>
                    }
                />

                <Card>
                    <CardContent className="p-4">
                        <div className="flex flex-col gap-4 md:flex-row md:items-center">
                            <div className="relative min-w-0 flex-1">
                                <Search className="text-muted-foreground absolute top-1/2 left-3 -translate-y-1/2" />
                                <Input
                                    placeholder="Search by name or email..."
                                    value={searchQuery}
                                    onChange={(e) => setSearchQuery(e.target.value)}
                                    className="pl-9"
                                />
                            </div>
                            <div className="flex flex-col gap-2 sm:flex-row">
                                <Select value={roleFilter} onValueChange={(value) => value && setRoleFilter(value)}>
                                    <SelectTrigger className="w-full sm:w-45">
                                        <SelectValue placeholder="Filter by role">
                                            {() => roleFilterLabels[roleFilter] ?? 'Filter by role'}
                                        </SelectValue>
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectGroup>
                                            <SelectItem value="all">All Roles</SelectItem>
                                            <SelectItem value="admin">Administrator</SelectItem>
                                            <SelectItem value="bac_chairman">BAC Chairman</SelectItem>
                                            <SelectItem value="bac_secretariat">BAC Secretariat</SelectItem>
                                            <SelectItem value="hope">HOPE</SelectItem>
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>
                                <Select value={statusFilter} onValueChange={(value) => value && setStatusFilter(value)}>
                                    <SelectTrigger className="w-full sm:w-45">
                                        <SelectValue placeholder="Filter by status">
                                            {() => statusFilterLabels[statusFilter] ?? 'Filter by status'}
                                        </SelectValue>
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectGroup>
                                            <SelectItem value="all">All Status</SelectItem>
                                            <SelectItem value="active">Active Lock</SelectItem>
                                            <SelectItem value="expired">Expired Lock</SelectItem>
                                        </SelectGroup>
                                    </SelectContent>
                                </Select>
                            </div>
                        </div>
                        {hasActiveFilters && (
                            <div className="text-muted-foreground mt-3 text-sm">
                                Showing {filteredAccounts.length} of {lockedAccounts.length} account(s)
                                {selectedAccounts.size > 0 && ` • ${selectedAccounts.size} selected`}
                            </div>
                        )}
                    </CardContent>
                </Card>

                {flash.error && (
                    <Card className="border-destructive/50 bg-destructive/10">
                        <CardContent className="p-4">
                            <div className="text-destructive flex items-center gap-2">
                                <AlertTriangle />
                                <span>{flash.error}</span>
                            </div>
                        </CardContent>
                    </Card>
                )}

                <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 sm:gap-4 lg:grid-cols-3">
                    {[
                        {
                            label: 'Total Locked Accounts',
                            value: filteredAccounts.length,
                            icon: ShieldOff,
                            iconClassName: 'bg-destructive/10 text-destructive',
                        },
                        {
                            label: 'Currently Locked',
                            value: filteredAccounts.filter((user) => user.is_currently_locked).length,
                            icon: AlertTriangle,
                            iconClassName: 'bg-warning/10 text-warning',
                        },
                        {
                            label: 'Total Failed Attempts',
                            value: filteredAccounts.reduce((sum, user) => sum + (user.failed_login_attempts || 0), 0),
                            icon: Clock,
                            iconClassName: 'bg-muted/50 text-muted-foreground',
                        },
                    ].map(({ label, value, icon: Icon, iconClassName }) => (
                        <Card key={label} className="shadow-sm">
                            <CardContent className="p-3 sm:p-4">
                                <div className="flex items-center justify-between">
                                    <div>
                                        <p className="text-muted-foreground text-xs font-medium sm:text-sm">{label}</p>
                                        <p className="text-xl font-bold sm:text-2xl">{value}</p>
                                    </div>
                                    <div className={cn('rounded-full p-1.5 sm:p-2', iconClassName)}>
                                        <Icon />
                                    </div>
                                </div>
                            </CardContent>
                        </Card>
                    ))}
                </div>

                <Card>
                    <CardHeader>
                        <CardTitle className="flex items-center justify-between text-base font-medium">
                            <span>Lock Activity Insights</span>
                            <Shield className="text-muted-foreground" />
                        </CardTitle>
                    </CardHeader>
                    <CardContent className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
                        <div className="flex flex-col gap-2">
                            <div className="text-muted-foreground text-sm">High-Risk Accounts</div>
                            <div className="flex items-baseline gap-2">
                                <span className="text-2xl font-bold">
                                    {filteredAccounts.filter((user) => (user.failed_login_attempts || 0) >= 3).length}
                                </span>
                                <Badge variant="destructive" className="text-xs">
                                    3+ attempts
                                </Badge>
                            </div>
                        </div>
                        <div className="flex flex-col gap-2">
                            <div className="text-muted-foreground text-sm">Accounts with 2FA</div>
                            <div className="flex items-baseline gap-2">
                                <span className="text-2xl font-bold">
                                    {filteredAccounts.filter((user) => user.two_factor_enabled).length}
                                </span>
                                <Badge
                                    variant="outline"
                                    className="bg-success/10 text-success border-success/50 text-xs"
                                >
                                    Protected
                                </Badge>
                            </div>
                        </div>
                        <div className="flex flex-col gap-2">
                            <div className="text-muted-foreground text-sm">Expiring Soon</div>
                            <div className="flex items-baseline gap-2">
                                <span className="text-2xl font-bold">
                                    {
                                        filteredAccounts.filter((user) => {
                                            if (!user.is_currently_locked || !user.lock_time_remaining) return false;
                                            return user.lock_time_remaining.includes('minute');
                                        }).length
                                    }
                                </span>
                                <Badge variant="outline" className="text-xs">
                                    {'<'}1 hour
                                </Badge>
                            </div>
                        </div>
                    </CardContent>
                </Card>

                {filteredAccounts.length === 0 ? (
                    <Card>
                        <CardContent className="flex justify-center px-6 py-12">
                            <Empty>
                                <EmptyHeader>
                                    <EmptyMedia variant="icon">
                                        <Shield className="h-8 w-8" />
                                    </EmptyMedia>
                                </EmptyHeader>
                                <EmptyTitle>No Locked Accounts Found</EmptyTitle>
                                <EmptyDescription>
                                    {searchQuery || roleFilter !== 'all' || statusFilter !== 'all'
                                        ? 'Try adjusting your search or filter criteria.'
                                        : 'There are currently no locked user accounts in the system.'}
                                </EmptyDescription>
                            </Empty>
                        </CardContent>
                    </Card>
                ) : (
                    <>
                        {/* Desktop Table */}
                        <Card className="hidden md:block">
                            <CardContent className="p-0">
                                <Table>
                                    <TableHeader>
                                        <TableRow>
                                            <TableHead className="w-12">
                                                <Checkbox
                                                    checked={
                                                        selectedAccounts.size === paginatedAccounts.length &&
                                                        paginatedAccounts.length > 0
                                                    }
                                                    onCheckedChange={toggleSelectAll}
                                                />
                                            </TableHead>
                                            <TableHead>User</TableHead>
                                            <TableHead>Role</TableHead>
                                            <TableHead className="hidden lg:table-cell">2FA Status</TableHead>
                                            <TableHead>Lock Status</TableHead>
                                            <TableHead>Failed Attempts</TableHead>
                                            <TableHead className="hidden xl:table-cell">Locked At</TableHead>
                                            <TableHead className="hidden xl:table-cell">Expires At</TableHead>
                                            <TableHead className="hidden lg:table-cell">Time Remaining</TableHead>
                                            <TableHead className="text-right">Actions</TableHead>
                                        </TableRow>
                                    </TableHeader>
                                    <TableBody>
                                        {isBusy
                                            ? Array.from({ length: 5 }).map((_, index) => (
                                                  <TableRow key={index}>
                                                      <TableCell>
                                                          <Skeleton />
                                                      </TableCell>
                                                      <TableCell>
                                                          <div className="flex items-center gap-3">
                                                              <Skeleton className="h-8 w-8 rounded-full" />
                                                              <div className="flex flex-col gap-2">
                                                                  <Skeleton className="h-4 w-32" />
                                                                  <Skeleton className="h-3 w-48" />
                                                              </div>
                                                          </div>
                                                      </TableCell>
                                                      <TableCell>
                                                          <Skeleton className="h-5 w-20" />
                                                      </TableCell>
                                                      <TableCell className="hidden lg:table-cell">
                                                          <Skeleton className="h-5 w-16" />
                                                      </TableCell>
                                                      <TableCell>
                                                          <Skeleton className="h-5 w-24" />
                                                      </TableCell>
                                                      <TableCell>
                                                          <Skeleton className="h-4 w-8" />
                                                      </TableCell>
                                                      <TableCell className="hidden xl:table-cell">
                                                          <Skeleton className="h-4 w-32" />
                                                      </TableCell>
                                                      <TableCell className="hidden xl:table-cell">
                                                          <Skeleton className="h-4 w-32" />
                                                      </TableCell>
                                                      <TableCell className="hidden lg:table-cell">
                                                          <Skeleton className="h-4 w-24" />
                                                      </TableCell>
                                                      <TableCell>
                                                          <Skeleton className="h-8 w-8 rounded" />
                                                      </TableCell>
                                                  </TableRow>
                                              ))
                                            : paginatedAccounts.map((user) => (
                                                  <TableRow key={user.id}>
                                                      <TableCell>
                                                          <Checkbox
                                                              checked={selectedAccounts.has(user.id)}
                                                              onCheckedChange={() => toggleAccountSelection(user.id)}
                                                          />
                                                      </TableCell>
                                                      <TableCell>
                                                          <div className="flex items-center gap-3">
                                                              <div className="bg-muted flex h-8 w-8 shrink-0 items-center justify-center rounded-full">
                                                                  <UserIcon className="text-muted-foreground" />
                                                              </div>
                                                              <div className="min-w-0">
                                                                  <div className="truncate font-medium">
                                                                      {user.name}
                                                                  </div>
                                                                  <div className="text-muted-foreground truncate text-sm">
                                                                      {user.email}
                                                                  </div>
                                                              </div>
                                                          </div>
                                                      </TableCell>
                                                      <TableCell>
                                                          <Badge className={getRoleBadgeColor(user.role)}>
                                                              {getRoleDisplayName(user.role)}
                                                          </Badge>
                                                      </TableCell>
                                                      <TableCell className="hidden lg:table-cell">
                                                          <div className="flex items-center gap-1">
                                                              {render2FABadge(!!user.two_factor_enabled)}
                                                          </div>
                                                      </TableCell>
                                                      <TableCell>
                                                          <Badge variant="outline" className={getLockStatusColor(user)}>
                                                              {user.is_currently_locked
                                                                  ? 'Active Lock'
                                                                  : 'Expired Lock'}
                                                          </Badge>
                                                      </TableCell>
                                                      <TableCell>
                                                          {renderFailedAttempts(user.failed_login_attempts)}
                                                      </TableCell>
                                                      <TableCell className="hidden xl:table-cell">
                                                          <div className="text-sm">
                                                              {formatDateTime(user.locked_at)}
                                                          </div>
                                                      </TableCell>
                                                      <TableCell className="hidden xl:table-cell">
                                                          <div className="text-sm">
                                                              {formatDateTime(user.lock_expires_at)}
                                                          </div>
                                                      </TableCell>
                                                      <TableCell className="hidden lg:table-cell">
                                                          <div className="text-sm">{renderTimeRemaining(user)}</div>
                                                      </TableCell>
                                                      <TableCell className="text-right">
                                                          {renderActionMenu(user)}
                                                      </TableCell>
                                                  </TableRow>
                                              ))}
                                    </TableBody>
                                </Table>
                            </CardContent>
                        </Card>

                        {/* Mobile Card View */}
                        <div className="md:hidden">
                            <div className="flex flex-col gap-4">
                                {isBusy
                                    ? Array.from({ length: 3 }).map((_, index) => (
                                          <Card key={index}>
                                              <CardContent className="p-4">
                                                  <div className="flex flex-col gap-4">
                                                      <div className="flex items-start justify-between">
                                                          <div className="flex items-center gap-3">
                                                              <Skeleton className="h-10 w-10 rounded-full" />
                                                              <div className="flex flex-col gap-2">
                                                                  <Skeleton className="h-4 w-32" />
                                                                  <Skeleton className="h-3 w-48" />
                                                              </div>
                                                          </div>
                                                          <Skeleton className="h-8 w-8" />
                                                      </div>
                                                      <div className="flex flex-col gap-2">
                                                          <Skeleton className="h-4 w-full" />
                                                          <Skeleton className="h-4 w-full" />
                                                          <Skeleton className="h-4 w-2/3" />
                                                      </div>
                                                  </div>
                                              </CardContent>
                                          </Card>
                                      ))
                                    : paginatedAccounts.map((user) => (
                                          <Card key={user.id}>
                                              <CardContent className="p-4">
                                                  <div className="flex flex-col gap-4">
                                                      {/* Header */}
                                                      <div className="flex items-start justify-between">
                                                          <div className="flex items-center gap-3">
                                                              <Checkbox
                                                                  checked={selectedAccounts.has(user.id)}
                                                                  onCheckedChange={() =>
                                                                      toggleAccountSelection(user.id)
                                                                  }
                                                              />
                                                              <div className="bg-muted flex h-10 w-10 items-center justify-center rounded-full">
                                                                  <UserIcon />
                                                              </div>
                                                              <div>
                                                                  <div className="font-medium">{user.name}</div>
                                                                  <div className="text-muted-foreground text-sm">
                                                                      {user.email}
                                                                  </div>
                                                              </div>
                                                          </div>
                                                          {renderActionMenu(user)}
                                                      </div>

                                                      {/* Details */}
                                                      <div className="flex flex-col gap-2 text-sm">
                                                          <div className="flex items-center justify-between">
                                                              <span className="text-muted-foreground">Role</span>
                                                              <Badge className={getRoleBadgeColor(user.role)}>
                                                                  {getRoleDisplayName(user.role)}
                                                              </Badge>
                                                          </div>
                                                          <div className="flex items-center justify-between">
                                                              <span className="text-muted-foreground">2FA Status</span>
                                                              {render2FABadge(!!user.two_factor_enabled, true)}
                                                          </div>
                                                          <div className="flex items-center justify-between">
                                                              <span className="text-muted-foreground">Lock Status</span>
                                                              <Badge
                                                                  variant="outline"
                                                                  className={getLockStatusColor(user)}
                                                              >
                                                                  {user.is_currently_locked
                                                                      ? 'Active Lock'
                                                                      : 'Expired Lock'}
                                                              </Badge>
                                                          </div>
                                                          <div className="flex items-center justify-between">
                                                              <span className="text-muted-foreground">
                                                                  Failed Attempts
                                                              </span>
                                                              {renderFailedAttempts(user.failed_login_attempts)}
                                                          </div>
                                                          <div className="flex items-center justify-between">
                                                              <span className="text-muted-foreground">Locked At</span>
                                                              <span>{formatDateTime(user.locked_at)}</span>
                                                          </div>
                                                          <div className="flex items-center justify-between">
                                                              <span className="text-muted-foreground">Expires At</span>
                                                              <span>{formatDateTime(user.lock_expires_at)}</span>
                                                          </div>
                                                          <div className="flex items-center justify-between">
                                                              <span className="text-muted-foreground">
                                                                  Time Remaining
                                                              </span>
                                                              {renderTimeRemaining(user)}
                                                          </div>
                                                          {user.locked_reason && (
                                                              <div className="bg-muted/50 mt-2 rounded-md p-2">
                                                                  <div className="text-muted-foreground mb-1 text-xs font-medium">
                                                                      Lock Reason
                                                                  </div>
                                                                  <div className="text-sm">{user.locked_reason}</div>
                                                              </div>
                                                          )}
                                                      </div>
                                                  </div>
                                              </CardContent>
                                          </Card>
                                      ))}
                            </div>
                        </div>
                        <div className="flex flex-wrap items-center justify-between gap-4">
                            <Field orientation="horizontal" className="w-fit">
                                <FieldLabel htmlFor="locked-accounts-rows-per-page">Rows per page</FieldLabel>
                                <Select
                                    items={pageSizeItems}
                                    value={String(pageSize)}
                                    onValueChange={(value) => {
                                        if (value !== null) handlePageSizeChange(Number(value));
                                    }}
                                >
                                    <SelectTrigger className="w-20" id="locked-accounts-rows-per-page">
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
                                                if (canGoPrevious) setPageIndex(pageIndex - 1);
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
                                                if (canGoNext) setPageIndex(pageIndex + 1);
                                            }}
                                        />
                                    </PaginationItem>
                                </PaginationContent>
                            </Pagination>
                        </div>
                    </>
                )}
            </div>

            <AlertDialog open={isUnlockDialogOpen} onOpenChange={setIsUnlockDialogOpen}>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>Unlock Account</AlertDialogTitle>
                        <AlertDialogDescription>
                            Are you sure you want to unlock the account for <strong>{selectedUser?.name}</strong>? This
                            will immediately allow them to log in again and reset their failed login attempts.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Cancel</AlertDialogCancel>
                        <AlertDialogAction onClick={confirmUnlockAccount}>Unlock Account</AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>

            <AlertDialog open={isResetDialogOpen} onOpenChange={setIsResetDialogOpen}>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>Reset Failed Login Attempts</AlertDialogTitle>
                        <AlertDialogDescription>
                            Are you sure you want to reset the failed login attempts for{' '}
                            <strong>{selectedUser?.name}</strong>? This will set their failed login attempts back to 0.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Cancel</AlertDialogCancel>
                        <AlertDialogAction onClick={confirmResetAttempts}>Reset Attempts</AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>

            <UserDetailsSheet open={isProfileDialogOpen} onOpenChange={setIsProfileDialogOpen} user={selectedUser} />

            <UserLoginHistorySheet
                open={isLoginHistoryDialogOpen}
                onOpenChange={setIsLoginHistoryDialogOpen}
                userId={selectedUser?.id ?? null}
                userName={selectedUser?.name}
            />
        </AppLayout>
    );
}
