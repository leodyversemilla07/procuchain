use app::services::workflow;

#[laravel::test]
fn workflow_stages_map_to_one_consistent_phase() {
    let pre_procurement = workflow::phase_for_stage("procurement_initiation");
    assert_eq!(pre_procurement.key, "pre_procurement");
    assert_eq!(pre_procurement.slug, "pre-procurement");
    assert_eq!(pre_procurement.display_name, "Pre-Procurement");

    let procurement = workflow::phase_for_stage("pre_bid_conference");
    assert_eq!(procurement.key, "procurement");
    assert_eq!(procurement.slug, "procurement");
    assert_eq!(procurement.display_name, "Procurement");

    let post_procurement = workflow::phase_for_stage("notice_to_proceed");
    assert_eq!(post_procurement.key, "post_procurement");
    assert_eq!(post_procurement.slug, "post-procurement");
    assert_eq!(post_procurement.display_name, "Post-Procurement");

    assert_eq!(
        workflow::phase_for_stage("request_for_quotation").key,
        "pre_procurement"
    );
    assert_eq!(workflow::phase_for_stage("abstract_of_quotations").key, "procurement");
}
