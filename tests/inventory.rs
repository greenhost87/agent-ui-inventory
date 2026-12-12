use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::{TempDir, tempdir};

fn project(files: &[(&str, &str)]) -> TempDir {
    let dir = tempdir().unwrap();
    for (name, source) in files {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, source).unwrap();
    }
    dir
}

fn run(root: &Path) -> Vec<u8> {
    let output = Command::new(env!("CARGO_BIN_EXE_agent-ui-inventory"))
        .arg(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "inventory failed with {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

fn interactions(dir: &TempDir) -> Vec<Value> {
    let report: Value = serde_json::from_slice(&run(dir.path())).unwrap();
    report["interactions"].as_array().unwrap().clone()
}

#[test]
fn hidden_and_disabled_buttons_remain_in_the_source_inventory() {
    let dir = project(&[(
        "src/Page.tsx",
        r#"export const Page = () => <>
  <button hidden onClick={save}>Save</button>
  <button disabled onClick={cancel}>Cancel</button>
</>;"#,
    )]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 2, "{rows:#?}");
    for line in [2, 3] {
        assert!(
            rows.iter().any(|row| row["line"] == line
                && row["component"] == "button"
                && row["interaction"] == "click"
                && row["attribute"] == "onClick"),
            "{rows:#?}"
        );
    }
}

#[test]
fn factory_call_is_one_click_without_resolving_its_return_value() {
    let dir = project(&[(
        "src/dialog/Save.tsx",
        r#"export const Save = ({ factory, id }) => (
  <button onClick={factory(id)}>Save</button>
);"#,
    )]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    let row = &rows[0];
    assert_eq!(row["file"], "src/dialog/Save.tsx");
    assert_eq!(row["line"], 2);
    assert_eq!(row["column"], 3);
    assert_eq!(row["component"], "button");
    assert_eq!(row["interaction"], "click");
    assert_eq!(row["attribute"], "onClick");
}

#[test]
fn native_button_has_a_click_even_without_a_handler() {
    let dir = project(&[(
        "src/Page.tsx",
        "export const Page = () => <button>Continue</button>;",
    )]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0]["component"], "button");
    assert_eq!(rows[0]["interaction"], "click");
}

#[test]
fn forwarded_clicks_belong_to_each_button_use_without_an_extra_internal_row() {
    let dir = project(&[(
        "src/Page.tsx",
        r#"function Button({ onClick, children }) {
  return <button onClick={onClick}>{children}</button>;
}
export const Page = () => <>
  <Button onClick={save}>Save</Button>
  <Button onClick={cancel}>Cancel</Button>
</>;"#,
    )]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 2, "{rows:#?}");
    for line in [5, 6] {
        assert!(
            rows.iter().any(|row| row["line"] == line
                && row["component"] == "Button"
                && row["interaction"] == "click"
                && row["attribute"] == "onClick"),
            "{rows:#?}"
        );
    }
}

#[test]
fn input_change_and_link_navigation_have_distinct_interactions() {
    let dir = project(&[(
        "src/Form.tsx",
        r#"export const Form = () => <>
  <input onChange={edit} />
  <a href="/help">Help</a>
</>;"#,
    )]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 2, "{rows:#?}");
    assert!(
        rows.iter().any(|row| row["component"] == "input"
            && row["attribute"] == "onChange"
            && row["interaction"] == "change"),
        "{rows:#?}"
    );
    assert!(
        rows.iter().any(|row| row["component"] == "a"
            && row["attribute"] == "href"
            && row["interaction"] == "click"),
        "{rows:#?}"
    );
}

#[test]
fn production_inventory_excludes_tests() {
    let source = "export const Page = () => <button onClick={save}>Save</button>;";
    let dir = project(&[
        ("src/Page.tsx", source),
        ("src/Page.test.tsx", source),
        ("src/Page.spec.tsx", source),
        ("tests/Page.tsx", source),
    ]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 1, "{rows:#?}");
    assert_eq!(rows[0]["file"], "src/Page.tsx");
}

#[test]
fn repeated_processes_emit_byte_identical_reports() {
    let dir = project(&[
        (
            "src/z.tsx",
            "export const Z = () => <input onChange={edit}/>;",
        ),
        (
            "src/a.tsx",
            "export const A = () => <button onClick={save}/>;",
        ),
    ]);
    assert_eq!(interactions(&dir).len(), 2);
    assert_eq!(run(dir.path()), run(dir.path()));
}

#[test]
fn interactions_do_not_depend_on_runtime_values_or_visibility() {
    let dir = project(&[(
        "src/Actions.tsx",
        r#"export const Controls = () => <>
    {isAdmin && <Button hidden disabled/>}
    {false && <div onClick={undefined} onClickCapture={audit} onKeyDown={press}/>}
    <Link to="/help" />
    <Tabs.Trigger value="account"/>
    <input type="hidden"/>
    <input type="text"/>
    <button onDoubleClick={open}/>
    <div role="button"/>
    <Panel onSave={save} onLoad={load} />
 </>;"#,
    )]);
    let rows = interactions(&dir);
    let actions: Vec<_> = rows
        .iter()
        .map(|r| r["interaction"].as_str().unwrap())
        .collect();
    assert_eq!(
        actions,
        [
            "click",
            "click",
            "keyDown",
            "click",
            "click",
            "fill",
            "fill",
            "doubleClick",
            "click"
        ]
    );
}

#[test]
fn ids_survive_line_and_handler_changes_and_distinguish_repetitions() {
    let dir = project(&[(
        "Page.tsx",
        "const A=()=> <><button onClick={save}>OK</button><button>OK</button></>;",
    )]);
    let before = interactions(&dir);
    assert_ne!(before[0]["id"], before[1]["id"]);
    fs::write(
        dir.path().join("Page.tsx"),
        "\n\nconst A=()=> <><button onClick={changed}>OK</button><button>OK</button></>;",
    )
    .unwrap();
    let after = interactions(&dir);
    assert_eq!(before[0]["id"], after[0]["id"]);
    assert_eq!(before[1]["id"], after[1]["id"]);
}

#[test]
fn malformed_sources_never_produce_a_partial_report() {
    let dir = project(&[
        ("A.tsx", "const a = <button/>"),
        ("B.tsx", "const b = <button"),
    ]);
    let output = Command::new(env!("CARGO_BIN_EXE_agent-ui-inventory"))
        .arg(dir.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("B.tsx"));
}

#[cfg(unix)]
#[test]
fn skips_symlinked_sources_and_directories() {
    let outside = project(&[("Secret.tsx", "const a=<button/>;")]);
    let dir = project(&[]);
    for (source, target) in [("Secret.tsx", "Other.tsx"), ("", "linked")] {
        std::os::unix::fs::symlink(outside.path().join(source), dir.path().join(target)).unwrap();
    }
    assert!(interactions(&dir).is_empty());
}

#[test]
fn literal_factories_require_known_imports() {
    let dir = project(&[(
        "View.tsx",
        r#"
 import React, {createElement as make} from "react";
 import {useRender} from "@base-ui/react/use-render";
 const first=make("button", {onClick:save});
 const second=React.createElement("a", {href:"/help"});
 const third=useRender({defaultTagName:"div",props:{onClick:cancel}});
 const fake=createElement("button",{onClick:save});
 const dynamic=make(tag,props);
 "#,
    )]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["component"], "button");
    assert_eq!(rows[1]["attribute"], "href");
    assert_eq!(rows[2]["component"], "div");
}

#[test]
fn literal_spreads_share_the_same_event_rules() {
    let dir = project(&[(
        "View.tsx",
        r#"const page=<><div {...{ onClick: save, onKeyDown: key }} /><Box {...unknown}/></>;"#,
    )]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["attribute"], "onClick");
    assert_eq!(rows[1]["attribute"], "onKeyDown");
}

#[test]
fn local_button_uses_keep_independent_gestures() {
    let dir = project(&[(
        "View.tsx",
        r#"
 function Button({number}) {return <button onClick={()=>open(number)} onFocus={focus}/>}
 const view=<><Button number={1}/><Button number={2}/></>;
 "#,
    )]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["interaction"], "focus");
    assert_eq!(rows[1]["component"], "Button");
    assert_eq!(rows[2]["component"], "Button");
}

#[test]
fn explicit_controls_and_decorative_lookalikes_are_distinct() {
    let dir = project(&[(
        "Settings.tsx",
        r#"const page=<>
 <ActionCtaLink to={target}/>
 <Input {...field}/>
 <PrimarySubmitButton disabled/>
 <RadioGroupItem value="small"/>
 <Select name="version"/>
 <Switch onCheckedChange={toggle}/>
 <SkeletonButton/>
 <ExternalLink size={20}/>
 <span contentEditable={false}/>
 </>;"#,
    )]);
    let rows = interactions(&dir);
    let actions: Vec<_> = rows
        .iter()
        .map(|r| r["interaction"].as_str().unwrap())
        .collect();
    assert_eq!(
        actions,
        ["click", "fill", "click", "click", "change", "change"]
    );
}

#[test]
fn a_second_wrapper_does_not_hide_the_native_definition() {
    let dir = project(&[(
        "Controls.tsx",
        r#"
 export function Button({onClick}) { return <button onClick={onClick}/> }
 export function IconButton({onClick}) { return <Button onClick={onClick}/> }
 "#,
    )]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["component"], "button");
}

#[test]
fn captures_pointer_composition_drag_and_dialog_events_once() {
    let dir = project(&[(
        "View.tsx",
        r#"<>
      <div onLostPointerCapture={f} onLostPointerCaptureCapture={f} onPointerCancel={f}
        onPointerOver={f} onCompositionEnd={f} onDragLeave={f} onDragEnter={f}/>
      <dialog onCancel={f}/><Editor onCancel={f}/>
    </>"#,
    )]);
    let rows = interactions(&dir);
    let actions: Vec<_> = rows
        .iter()
        .map(|r| r["interaction"].as_str().unwrap())
        .collect();
    assert_eq!(
        actions,
        [
            "compositionEnd",
            "dragEnter",
            "dragLeave",
            "hover",
            "lostPointerCapture",
            "pointerCancel",
            "cancel"
        ]
    );
}

#[test]
fn literal_listeners_skip_environment_changes_and_custom_events() {
    let dir = project(&[(
        "View.tsx",
        r#"
        const query = window.matchMedia("(min-width: 700px)");
        query.addEventListener("change", handler);
        form.addEventListener("change", handler);
        document.addEventListener("keydown", handler);
        host.addEventListener("dblclick", handler);
        host.addEventListener(eventName, handler);
        host.addEventListener("press", handler);
        window.addEventListener("resize", handler);
        host.removeEventListener("wheel", handler);
    "#,
    )]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["component"], "form");
    assert_eq!(rows[1]["interaction"], "keyDown");
    assert_eq!(rows[1]["attribute"], "addEventListener");
    assert_eq!(rows[2]["interaction"], "doubleClick");
}

#[test]
fn spread_helpers_read_only_immediate_handler_properties() {
    let dir = project(&[(
        "Menu.tsx",
        r#"<>
        <div {...getItemProps({ onClick, onKeyDown, options: {onDrop} })} role="menuitemcheckbox"/>
        <div role="menuitemradio"/><div role="searchbox"/>
        <div role="listbox"/><div role="scrollbar"/>
    </>"#,
    )]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 6);
    assert_eq!(rows[0]["attribute"], "onClick");
    assert_eq!(rows[1]["interaction"], "keyDown");
    assert!(rows[2..].iter().all(|r| r["attribute"] == "role"));
}

#[test]
fn ignores_client_and_server_test_suffixes() {
    let dir = project(&[
        ("View.clienttest.tsx", "<button/>"),
        ("View.servertest.jsx", "<button/>"),
        ("Contest.tsx", "<button/>"),
    ]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["file"], "Contest.tsx");
}

#[test]
fn distinguishes_component_targets_and_delegated_triggers() {
    let dir = project(&[(
        "Targets.tsx",
        r#"<>
        <ReactFlow onNodeClick={a} onPaneClick={b} onEdgeClick={c}/>
        <Calendar onDayClick={a} onDayMouseEnter={b} onDayMouseLeave={c}/>
        <SelectItem value="a">A</SelectItem>
        <Collapsible.Trigger>More</Collapsible.Trigger>
        <Collapsible.Trigger asChild><button>Next</button></Collapsible.Trigger>
        <DrawerContent onInteractOutside={a} onPointerDownOutside={b}/>
    </>"#,
    )]);
    let rows = interactions(&dir);
    let actions: Vec<_> = rows
        .iter()
        .map(|r| r["interaction"].as_str().unwrap())
        .collect();
    assert_eq!(
        actions,
        [
            "edgeClick",
            "nodeClick",
            "paneClick",
            "dayClick",
            "dayHover",
            "dayLeave",
            "click",
            "click",
            "click",
            "interactOutside",
            "pointerDownOutside"
        ]
    );
}

#[test]
fn textual_labels_need_an_association_or_handler() {
    let dir = project(&[(
        "Labels.tsx",
        r#"<>
      <label>{t("name")}</label>
      <label htmlFor="name">Name</label>
      <label><input/></label>
      <label onClick={f}>Action</label>
      <label {...props}>Dynamic</label>
    </>"#,
    )]);
    let rows = interactions(&dir);
    assert_eq!(rows.len(), 5);
    assert!(rows.iter().all(|r| r["line"] != 2));
}

#[test]
fn menu_wrappers_do_not_add_clicks_to_a_single_explicit_target() {
    let dir = project(&[(
        "Menu.tsx",
        r#"<>
      <DropdownMenuTrigger asChild>{/* note */}<Button/></DropdownMenuTrigger>
      <DropdownMenuItem><DropdownItem onClick={edit}/></DropdownMenuItem>
      <DropdownMenuItem onSelect={handle}><DropdownItem onClick={open}/></DropdownMenuItem>
      <DropdownMenuItem><Icon/> Save</DropdownMenuItem>
      <DropdownMenuItem><DropdownItem href="/link"/></DropdownMenuItem>
    </>"#,
    )]);
    let rows = interactions(&dir);
    let attrs: Vec<_> = rows
        .iter()
        .map(|r| r["attribute"].as_str().unwrap())
        .collect();
    assert_eq!(
        attrs,
        [
            "component",
            "onClick",
            "onSelect",
            "onClick",
            "component",
            "href"
        ]
    );
}
