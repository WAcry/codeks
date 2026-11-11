// codeks 0041: executor-owned skill settings take effect on the next task.
use super::*;
use pretty_assertions::assert_eq;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn next_task_refreshes_executor_skill_rules_without_forcing_a_rescan() -> Result<()> {
    skip_if_no_network!(Ok(()));
    const SKILL_PATH: &str = "file:///inert-sentinel/SKILL.md";
    let executor = Executor::start(/*supports_v2*/ true, DiscoveryFailure::None).await?;
    let mut inventory = json!({
        "plugins": [],
        "skills": [{
            "name": "inert-sentinel",
            "description": "A skill with executor-owned settings",
            "path": SKILL_PATH,
            "discoveryRoot": {"id": "codex-home-skills", "path": "file:///"}
        }],
        "disabledSkillPaths": [],
        "warnings": []
    });
    *executor.inventory.lock().await = Some(inventory.clone());
    let mut extensions = ExtensionRegistryBuilder::new();
    install_with_providers(
        &mut extensions,
        SkillProviders::new().with_executor_provider(Arc::new(
            ExecutorSkillProvider::new_with_restriction_product(/*restriction_product*/ None),
        )),
        |_config: &Config| SkillsExtensionConfig {
            include_instructions: true,
            catalog_layout: Default::default(),
            catalog_deltas_enabled: false,
            omit_descriptions: false,
            max_context_tokens: None,
            bundled_skills_enabled: false,
            cloud_skill_enabled: false,
        },
    );
    let model = responses::start_mock_server().await;
    let test = test_codex()
        .with_exec_server_url(executor.url.clone())
        .with_extensions(Arc::new(extensions.build()))
        .with_config(|config| {
            config
                .features
                .enable(Feature::ExecutorCapabilityDiscoveryV2)
                .unwrap();
        })
        .build_with_auto_env(&model)
        .await?;
    let mut previous_snapshot = None;
    for (turn, disabled) in [false, true, true, false].into_iter().enumerate() {
        inventory["disabledSkillPaths"] = if disabled {
            json!([SKILL_PATH])
        } else {
            json!([])
        };
        *executor.inventory.lock().await = Some(inventory.clone());
        let requests_before = executor.requests.lock().await.len();
        let response = responses::mount_sse_once(
            &model,
            responses::sse(vec![responses::ev_completed(&format!("turn-{turn}"))]),
        )
        .await;
        let prompt = format!("Use the selected skill on turn {turn}.");
        test.codex
            .start_or_steer_turn(TurnInputRequest::user_input(vec![
                UserInput::Text {
                    text: prompt.clone(),
                    text_elements: Vec::new(),
                },
                UserInput::Mention {
                    name: "inert-sentinel".into(),
                    path: "skill://codex-home-skills/inert-sentinel/SKILL.md".into(),
                },
            ]))
            .await?;
        core_test_support::wait_for_event(&test.codex, |ev| {
            matches!(ev, EventMsg::TurnComplete(_))
        })
        .await;
        let user_texts = response.single_request().message_input_texts("user");
        let turn_start = user_texts
            .iter()
            .rposition(|text| text.contains(&prompt))
            .context("current turn input")?;
        assert_eq!(
            user_texts[turn_start..]
                .iter()
                .any(|text| text.contains("Sentinel instructions from the captured executor")),
            !disabled,
            "only an enabled skill may contribute instructions on turn {turn}",
        );
        let requests = executor.requests.lock().await;
        let calls = &requests[requests_before..];
        assert_eq!(
            calls
                .iter()
                .any(|call| call["method"] == "fs/open" && call["params"]["path"] == SKILL_PATH),
            !disabled,
            "only an enabled explicit selection may open SKILL.md on turn {turn}",
        );
        assert!(
            calls
                .iter()
                .all(|call| call["method"] != "capabilities/discoverV2"
                    || call["params"]["forceReload"] != true)
        );
        drop(requests);
        let snapshots = test
            .codex
            .thread_extension_data()
            .get::<Vec<ExecutorCapabilityDiscoveryV2Snapshot>>()
            .context("session discovery snapshots")?;
        let current = snapshots
            .first()
            .context("executor snapshot")?
            .result
            .as_ref()
            .map_err(|err| anyhow::anyhow!("{err}"))?;
        if turn == 2 {
            assert!(
                Arc::ptr_eq(
                    previous_snapshot
                        .as_ref()
                        .context("previous disabled snapshot")?,
                    current
                ),
                "an unchanged projection should retain its identity across tasks"
            );
        }
        previous_snapshot = Some(Arc::clone(current));
    }
    Ok(())
}
