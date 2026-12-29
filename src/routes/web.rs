use laravel::prelude::*;

use crate::http::handlers::{
    audit_logs, auth, blockchain_explorer, blockchain_jobs, blockchain_network, blockchain_sync, blocked_ips,
    dashboard, document_downloads, email_verification, integrity_breaches, integrity_repairs, invitations,
    locked_accounts, login_logs, notifications, pdf_viewer, procurement_archives, procurement_corrections,
    procurement_delivery_details, procurement_document_corrections, procurement_documents, procurement_initiation,
    procurement_stage_actions, procurement_stage_decisions, procurement_stage_repetitions, procurement_verification,
    procurements, reports, settings, shared_ledger, stage_document_configs, two_factor, user_invitations, users,
    workflow, workflow_configs,
};
use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequirePassword};
use laravel::http::middleware::{LimitUploads, Throttle};

use crate::http::middleware::{UserRole, ensure_role};

pub fn routes(route: &mut Router) {
    route.permanent_redirect("/admin", "/admin/dashboard");
    route.permanent_redirect("/bac-secretariat", "/bac-secretariat/dashboard");
    route.permanent_redirect("/bac-chairman", "/bac-chairman/dashboard");
    route.permanent_redirect("/hope", "/hope/dashboard");
    route.inertia("/", "home");
    route.inertia("/about", "about");
    route.inertia("/team", "team");
    route.inertia("/contact", "contact");
    route.inertia("/privacy", "privacy");
    route.inertia("/terms", "terms");
    route.get("/workflow", workflow::show);
    route.get("/invitation/{token}", invitations::show);
    route.post("/invitation/{token}/accept", invitations::accept);
    auth::guest_routes(route);
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/two-factor-challenge", two_factor::challenge_page);
        route
            .post("/two-factor-challenge", two_factor::challenge)
            .middleware(Throttle::per_minute(5).bucket("two-factor-challenge"));
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/email/verify", email_verification::notice);
        route
            .post("/email/verification-notification", email_verification::resend)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/email/verify/{id}/{hash}", email_verification::verify)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
        route.middleware(RequirePassword::default()).group(|route| {
            route.get("/settings/two-factor", two_factor::show);
            route.post("/user/two-factor-authentication", two_factor::store);
            route.delete("/user/two-factor-authentication", two_factor::destroy);
            route.get("/user/two-factor-qr-code", two_factor::qr_code);
            route.get("/user/two-factor-secret-key", two_factor::secret_key);
            route.post("/user/confirmed-two-factor-authentication", two_factor::confirm);
            route.get("/user/two-factor-recovery-codes", two_factor::recovery_codes);
            route.post("/user/two-factor-recovery-codes", two_factor::regenerate_recovery_codes);
        });
        route.get("/dashboard", dashboard::show);
        route.get("/notifications", notifications::index);
        route.post("/notifications/{id}/mark-as-read", notifications::mark_as_read);
        route.post("/notifications/mark-all-as-read", notifications::mark_all_as_read);
        route.get("/admin/shared-ledger", shared_ledger::admin);
        route.get("/bac-secretariat/shared-ledger", shared_ledger::bac_secretariat);
        route.get("/bac-chairman/shared-ledger", shared_ledger::bac_chairman);
        route.get("/hope/shared-ledger", shared_ledger::hope);
        route.get("/admin/dashboard", dashboard::admin);
        route.get(
            "/admin/integrity-breaches/mirror-status",
            integrity_breaches::mirror_status,
        );
        route.get("/admin/integrity-breaches", integrity_breaches::index);
        route
            .post(
                "/admin/integrity-breaches/verify-and-repair",
                integrity_breaches::verify_and_repair,
            )
            .middleware(Throttle::per_minute(5).bucket("integrity-verify-and-repair"));
        route
            .get(
                "/admin/integrity-breaches/verify-status",
                integrity_breaches::verify_status,
            )
            .middleware(Throttle::per_minute(30).bucket("integrity-verify-status"));
        route
            .post("/admin/integrity-breaches/repair-pr", integrity_repairs::repair_pr)
            .middleware(Throttle::per_minute(5).bucket("integrity-repair-pr"));
        route
            .post("/admin/integrity-breaches/{id}/repair", integrity_repairs::store)
            .middleware(Throttle::per_minute(5).bucket("integrity-repair"));
        route
            .post("/admin/integrity-audit-logs/{id}/repair", integrity_repairs::store)
            .middleware(Throttle::per_minute(5).bucket("integrity-repair"));
        route.get("/admin/integrity-breaches/detail/{id}", integrity_breaches::show);
        route.get("/admin/integrity-audit-logs", integrity_breaches::audit_index);
        route.get(
            "/admin/integrity-audit-logs/report/{run_id}",
            integrity_breaches::verification_report,
        );
        route.get(
            "/admin/integrity-audit-logs/detail/{id}",
            integrity_breaches::audit_show,
        );
        route.middleware(ensure_role(UserRole::Admin)).group(|route| {
            route
                .post("/admin/sync-blockchain", blockchain_sync::store)
                .middleware(Throttle::per_minute(5).bucket("sync-blockchain"));
            route.get("/admin/blockchain-explorer", blockchain_explorer::index);
            route.get("/admin/network", blockchain_network::index);
            route.get("/admin/network/data", blockchain_network::data);
            route
                .get("/admin/blockchain-explorer/block", blockchain_explorer::block)
                .middleware(Throttle::per_minute(60).bucket("blockchain-explorer"));
            route
                .get(
                    "/admin/blockchain-explorer/transaction",
                    blockchain_explorer::transaction,
                )
                .middleware(Throttle::per_minute(60).bucket("blockchain-explorer"));
            route
                .get(
                    "/admin/blockchain-explorer/stream/{stream}/items",
                    blockchain_explorer::stream_items,
                )
                .middleware(Throttle::per_minute(60).bucket("blockchain-explorer"));
            route
                .get(
                    "/admin/blockchain-explorer/address/{address}",
                    blockchain_explorer::address,
                )
                .middleware(Throttle::per_minute(60).bucket("blockchain-explorer"));
            route
                .get("/admin/blockchain-explorer/search", blockchain_explorer::search)
                .middleware(Throttle::per_minute(30).bucket("blockchain-explorer-search"));
        });
        route.get("/admin/procurements-list", procurements::index);
        route.get("/admin/procurements-list/{pr_number}", procurements::show);
        route.get("/admin/invitations", user_invitations::index);
        route.post("/admin/invitations", user_invitations::store);
        route.post("/admin/invitations/{id}/resend", user_invitations::resend);
        route.delete("/admin/invitations/{id}", user_invitations::destroy);
        route.get("/admin/users", users::index);
        route.post("/admin/users", users::store);
        route.put("/admin/users/{user}", users::update);
        route.delete("/admin/users/{user}", users::destroy);
        route.delete("/admin/users", users::bulk_delete);
        route.post("/admin/users/{user}/reset-password", users::reset_password);
        route.get("/admin/accounts/locked", locked_accounts::index);
        route.get("/admin/audit-log", audit_logs::index);
        route.get("/admin/reports", reports::index);
        route
            .post("/admin/reports/generate", reports::generate)
            .middleware(Throttle::per_minute(10).bucket("reports-generate"));
        route
            .post("/admin/reports/export", reports::export)
            .middleware(Throttle::per_minute(10).bucket("reports-export"));
        route
            .post("/admin/reports/search", reports::search)
            .middleware(Throttle::per_minute(30).bucket("reports-search"));
        route.get("/bac-chairman/reports", reports::index);
        route
            .post("/bac-chairman/reports/generate", reports::generate)
            .middleware(Throttle::per_minute(10).bucket("reports-generate"));
        route
            .post("/bac-chairman/reports/export", reports::export)
            .middleware(Throttle::per_minute(10).bucket("reports-export"));
        route
            .post("/bac-chairman/reports/search", reports::search)
            .middleware(Throttle::per_minute(30).bucket("reports-search"));
        route.get("/bac-secretariat/reports", reports::index);
        route
            .post("/bac-secretariat/reports/generate", reports::generate)
            .middleware(Throttle::per_minute(10).bucket("reports-generate"));
        route
            .post("/bac-secretariat/reports/export", reports::export)
            .middleware(Throttle::per_minute(10).bucket("reports-export"));
        route
            .post("/bac-secretariat/reports/search", reports::search)
            .middleware(Throttle::per_minute(30).bucket("reports-search"));
        route.get("/hope/reports", reports::index);
        route
            .post("/hope/reports/generate", reports::generate)
            .middleware(Throttle::per_minute(10).bucket("reports-generate"));
        route
            .post("/hope/reports/export", reports::export)
            .middleware(Throttle::per_minute(10).bucket("reports-export"));
        route
            .post("/hope/reports/search", reports::search)
            .middleware(Throttle::per_minute(30).bucket("reports-search"));
        route.get("/admin/login-logs", login_logs::index);
        route.get("/admin/login-logs/recent", login_logs::recent);
        route.get("/admin/login-logs/statistics", login_logs::statistics);
        route.get("/admin/login-logs/suspicious", login_logs::suspicious);
        route.get("/admin/login-logs/blocked-ips", blocked_ips::index);
        route.post("/admin/login-logs/block-ip", blocked_ips::store);
        route.post("/admin/login-logs/unblock-ip", blocked_ips::destroy);
        route.post("/admin/accounts/{user}/lock", locked_accounts::lock);
        route.post("/admin/accounts/{user}/unlock", locked_accounts::unlock);
        route.post("/admin/accounts/{user}/reset-attempts", locked_accounts::reset_attempts);
        route.post("/admin/accounts/bulk-unlock", locked_accounts::bulk_unlock);
        route.post(
            "/admin/accounts/bulk-reset-attempts",
            locked_accounts::bulk_reset_attempts,
        );
        route.get("/user/confirm-password", auth::show_confirm_password);
        route
            .post("/user/confirm-password", auth::confirm_password)
            .middleware(Throttle::per_minute(6).bucket("password-confirm"));
        route.get("/settings", settings::edit_profile);
        route.get("/settings/profile", settings::edit_profile);
        route.patch("/settings/profile", settings::update_profile);
        route.delete("/settings/profile", settings::destroy_profile);
        route.get("/settings/password", settings::edit_password);
        route
            .put("/settings/password", settings::update_password)
            .middleware(Throttle::per_minute(6).bucket("password-update"));
        route.get("/settings/email-notification", settings::edit_email_notifications);
        route.patch("/settings/email-notification", settings::update_email_notifications);
        route.get("/settings/push-notification", settings::edit_push_notifications);
        route.get(
            "/settings/push-notification/subscriptions",
            settings::push_subscriptions,
        );
        route.post(
            "/settings/push-notification/subscribe",
            settings::subscribe_push_notifications,
        );
        route.delete(
            "/settings/push-notification/unsubscribe",
            settings::unsubscribe_push_notifications,
        );
        route.get(
            "/settings/notification-preferences",
            settings::edit_notification_preferences,
        );
        route.patch(
            "/settings/notification-preferences",
            settings::update_notification_preferences,
        );
        route.inertia("/settings/appearance", "settings/appearance-settings");
        route.get("/bac-secretariat/dashboard", dashboard::bac_secretariat);
        route.get("/bac-chairman/dashboard", dashboard::bac_chairman);
        route.get("/bac-chairman/procurements-list", procurements::index);
        route.get("/bac-chairman/procurements-list/{pr_number}", procurements::show);
        route.get("/hope/dashboard", dashboard::hope);
        route.get("/hope/procurements-list", procurements::index);
        route.get("/hope/procurements-list/{pr_number}", procurements::show);
        route.get("/admin/workflow-config", workflow_configs::index);
        route.get("/admin/workflow-config/{mode}/edit", workflow_configs::edit);
        route.get("/admin/workflow-config/{mode}/preview", workflow_configs::preview);
        route.put("/admin/workflow-config/{mode}", workflow_configs::update_config);
        route.post("/admin/workflow-config/{mode}/reset", workflow_configs::reset);
        route.get("/admin/stage-documents", stage_document_configs::index);
        route.get(
            "/admin/stage-documents/{mode}/{stage}/edit",
            stage_document_configs::edit,
        );
        route.put(
            "/admin/stage-documents/{mode}/{stage}",
            stage_document_configs::update_config,
        );
        route.post(
            "/admin/stage-documents/{mode}/{stage}/reset",
            stage_document_configs::reset,
        );
        route.post("/logout", auth::logout);
        route
            .post("/user/logout-other-devices", auth::logout_other_devices)
            .middleware(Throttle::per_minute(6).bucket("logout-other-devices"));
        route.get("/files/{*file_key}", document_downloads::show);
        route.get("/pdf-viewer/{*file_key}", pdf_viewer::show);
        route.get("/bac-secretariat/procurement-initiation", procurement_initiation::show);
        route.get(
            "/bac-secretariat/procurement-initiation/{pr_number}",
            procurement_documents::show_initiation,
        );
        route.get(
            "/bac-secretariat/procurement-initiation/{pr_number}/document-guide",
            procurement_documents::initiation_document_guide,
        );
        route.post(
            "/bac-secretariat/procurement-initiation/{pr_number}/validate-upload",
            procurement_documents::validate_initiation_upload,
        );
        route
            .post(
                "/bac-secretariat/procurement-initiation/{pr_number}/upload-document",
                procurement_documents::store_initiation,
            )
            .middleware(LimitUploads::megabytes(55));
        route.post(
            "/bac-secretariat/procurement-initiation/{pr_number}/complete",
            procurement_stage_actions::complete_initiation,
        );
        route.get("/bac-secretariat/procurements-list", procurements::index);
        route.get("/bac-secretariat/procurements-list/{pr_number}", procurements::show);
        route.get("/procurement/{pr_number}/verification", procurement_verification::show);
        route.post("/procurement/{pr_number}/verify", procurement_verification::verify);
        route.post(
            "/procurement/{pr_number}/verify/integrity",
            procurement_verification::verify_integrity,
        );
        route.post(
            "/documents/verify/{*file_key}",
            procurement_verification::verify_document_by_file_key,
        );
        route.get(
            "/procurements/{pr_number}/blockchain-status",
            procurements::blockchain_status,
        );
        route.get("/procurements/{pr_number}/corrections", procurement_corrections::show);
        route.post("/procurements/{pr_number}/corrections", procurement_corrections::store);
        route.get(
            "/procurements/{pr_number}/corrections/history",
            procurement_corrections::history,
        );
        route.get(
            "/procurements/{pr_number}/corrections/check",
            procurement_corrections::check,
        );
        route
            .post("/documents/{txid}/correct", procurement_document_corrections::store)
            .middleware(LimitUploads::megabytes(55));
        route.get(
            "/procurements/{pr_number}/document-corrections/history",
            procurement_document_corrections::history,
        );
        route.get(
            "/documents/{txid}/corrections/check",
            procurement_document_corrections::check,
        );
        route.post(
            "/bac-secretariat/procurement/{pr_number}/archive",
            procurement_archives::store,
        );
        route.delete(
            "/bac-secretariat/procurement/{pr_number}/archive",
            procurement_archives::destroy,
        );
        route.get(
            "/bac-secretariat/procurement/{pr_number}/{stage}",
            procurement_documents::show,
        );
        route.get(
            "/bac-secretariat/pre-procurement/{pr_number}/{stage}",
            procurement_documents::show,
        );
        route.get(
            "/bac-secretariat/post-procurement/{pr_number}/{stage}",
            procurement_documents::show,
        );
        route.get(
            "/bac-secretariat/procurement/{pr_number}/{stage}/document-guide",
            procurement_documents::document_guide_json,
        );
        route.get(
            "/bac-secretariat/pre-procurement/{pr_number}/{stage}/document-guide",
            procurement_documents::document_guide_json,
        );
        route.get(
            "/bac-secretariat/post-procurement/{pr_number}/{stage}/document-guide",
            procurement_documents::document_guide_json,
        );
        route.get(
            "/bac-secretariat/procurement/{pr_number}/{stage}/check-completion",
            procurement_documents::check_completion,
        );
        route.get(
            "/bac-secretariat/pre-procurement/{pr_number}/{stage}/check-completion",
            procurement_documents::check_completion,
        );
        route.get(
            "/bac-secretariat/post-procurement/{pr_number}/{stage}/check-completion",
            procurement_documents::check_completion,
        );
        route.post(
            "/bac-secretariat/procurement/{pr_number}/{stage}/validate-upload",
            procurement_documents::validate_upload,
        );
        route.post(
            "/bac-secretariat/pre-procurement/{pr_number}/{stage}/validate-upload",
            procurement_documents::validate_upload,
        );
        route.post(
            "/bac-secretariat/post-procurement/{pr_number}/{stage}/validate-upload",
            procurement_documents::validate_upload,
        );
        route
            .post(
                "/bac-secretariat/procurement/{pr_number}/{stage}/upload-document",
                procurement_documents::store,
            )
            .middleware(LimitUploads::megabytes(55));
        route
            .post(
                "/bac-secretariat/pre-procurement/{pr_number}/{stage}/upload-document",
                procurement_documents::store,
            )
            .middleware(LimitUploads::megabytes(55));
        route
            .post(
                "/bac-secretariat/post-procurement/{pr_number}/{stage}/upload-document",
                procurement_documents::store,
            )
            .middleware(LimitUploads::megabytes(55));
        route.post(
            "/bac-secretariat/procurement/{pr_number}/{stage}/complete",
            procurement_stage_actions::complete,
        );
        route.post(
            "/bac-secretariat/pre-procurement/{pr_number}/{stage}/complete",
            procurement_stage_actions::complete,
        );
        route.post(
            "/bac-secretariat/post-procurement/{pr_number}/{stage}/complete",
            procurement_stage_actions::complete,
        );
        route.post(
            "/bac-secretariat/procurement/{pr_number}/{stage}/skip",
            procurement_stage_actions::skip,
        );
        route.post(
            "/bac-secretariat/pre-procurement/{pr_number}/{stage}/skip",
            procurement_stage_actions::skip,
        );
        route.post(
            "/bac-secretariat/post-procurement/{pr_number}/{stage}/skip",
            procurement_stage_actions::skip,
        );
        route.post(
            "/bac-secretariat/procurement/{pr_number}/{stage}/repeat",
            procurement_stage_repetitions::store,
        );
        route.post(
            "/bac-secretariat/post-procurement/{pr_number}/delivery-details",
            procurement_delivery_details::store,
        );
        route.post(
            "/bac-secretariat/publish-pre-procurement-conference-decision",
            procurement_stage_decisions::pre_procurement_conference,
        );
        route.post(
            "/bac-secretariat/publish-pre-bid-conference-decision",
            procurement_stage_decisions::pre_bid_conference,
        );
        route.post(
            "/bac-secretariat/publish-supplemental-bid-bulletin-decision",
            procurement_stage_decisions::supplemental_bid_bulletin,
        );
        route.post("/bac-secretariat/initiate-procurement", procurement_initiation::store);
        route.get("/blockchain-job/{job_id}/status", blockchain_jobs::status);
    });

    route.fallback(async || laravel::abort(404));
}
