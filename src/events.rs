// A capture handler and a bubble handler share the same gesture.
const HANDLERS: &[(&str, &str)] = &[
    ("onClick", "click"),
    ("onPress", "click"),
    ("onDoubleClick", "doubleClick"),
    ("onAuxClick", "auxClick"),
    ("onContextMenu", "contextMenu"),
    ("onChange", "change"),
    ("onValueChange", "change"),
    ("onCheckedChange", "change"),
    ("onInput", "input"),
    ("onSubmit", "submit"),
    ("onReset", "reset"),
    ("onSelect", "select"),
    ("onToggle", "toggle"),
    ("onKeyDown", "keyDown"),
    ("onKeyUp", "keyUp"),
    ("onKeyPress", "keyPress"),
    ("onFocus", "focus"),
    ("onBlur", "blur"),
    ("onPaste", "paste"),
    ("onCopy", "copy"),
    ("onCut", "cut"),
    ("onMouseEnter", "hover"),
    ("onMouseOver", "hover"),
    ("onPointerEnter", "hover"),
    ("onPointerMove", "pointerMove"),
    ("onMouseMove", "mouseMove"),
    ("onMouseOut", "leave"),
    ("onPointerOut", "leave"),
    ("onMouseLeave", "leave"),
    ("onPointerLeave", "leave"),
    ("onPointerDown", "pointerDown"),
    ("onPointerUp", "pointerUp"),
    ("onMouseDown", "mouseDown"),
    ("onMouseUp", "mouseUp"),
    ("onDragStart", "drag"),
    ("onDrag", "drag"),
    ("onDragOver", "dragOver"),
    ("onDragEnd", "dragEnd"),
    ("onTouchMove", "touchMove"),
    ("onDrop", "drop"),
    ("onTouchStart", "touchStart"),
    ("onTouchEnd", "touchEnd"),
    ("onWheel", "wheel"),
    ("onScroll", "scroll"),
    ("onPointerOver", "hover"),
    ("onPointerCancel", "pointerCancel"),
    ("onGotPointerCapture", "gotPointerCapture"),
    ("onLostPointerCapture", "lostPointerCapture"),
    ("onDragEnter", "dragEnter"),
    ("onDragLeave", "dragLeave"),
    ("onTouchCancel", "touchCancel"),
    ("onCompositionStart", "compositionStart"),
    ("onCompositionUpdate", "compositionUpdate"),
    ("onCompositionEnd", "compositionEnd"),
    ("onBeforeInput", "beforeInput"),
    ("onScrollEnd", "scrollEnd"),
];

pub fn jsx(tag: &str, name: &str) -> Option<&'static str> {
    if !name.starts_with("on") {
        return None;
    }
    let lookup = |key: &str| {
        if let Some(action) = component_handler(tag, key) {
            return Some(action);
        }
        HANDLERS
            .iter()
            .find(|&&(handler, _)| handler == key)
            .map(|&(_, action)| action)
    };
    // LostPointerCapture is itself an event name.
    lookup(name).or_else(|| name.strip_suffix("Capture").and_then(lookup))
}

fn component_handler(tag: &str, key: &str) -> Option<&'static str> {
    match (tag, key) {
        ("dialog", "onCancel") => Some("cancel"),
        ("ReactFlow", "onNodeClick") => Some("nodeClick"),
        ("ReactFlow", "onEdgeClick") => Some("edgeClick"),
        ("ReactFlow", "onPaneClick") => Some("paneClick"),
        ("ReactFlow", "onNodeDrag" | "onNodeDragStart" | "onNodeDragStop") => Some("nodeDrag"),
        ("Calendar" | "DayPicker", "onDayClick") => Some("dayClick"),
        ("Calendar" | "DayPicker", "onDayMouseEnter") => Some("dayHover"),
        ("Calendar" | "DayPicker", "onDayMouseLeave") => Some("dayLeave"),
        ("Calendar", "onEventClick") => Some("eventClick"),
        ("Calendar", "onEmptyCellClick") => Some("emptyCellClick"),
        (_, "onRowClick") => Some("rowClick"),
        (_, "onPointerDownOutside") => Some("pointerDownOutside"),
        (_, "onInteractOutside") => Some("interactOutside"),
        (_, "onFocusOutside") => Some("focusOutside"),
        (_, "onEscapeKeyDown") => Some("escapeKeyDown"),
        _ => None,
    }
}

pub fn dom(name: &str) -> Option<&'static str> {
    match name {
        "selectionchange" => Some("selectionChange"),
        "dblclick" => Some("doubleClick"),
        "focusin" => Some("focus"),
        "focusout" => Some("blur"),
        "cancel" => Some("cancel"),
        "press" | "valuechange" | "checkedchange" | "doubleclick" => None,
        _ if name.bytes().all(|b| b.is_ascii_lowercase()) => HANDLERS
            .iter()
            .find(|&&(handler, _)| handler[2..].eq_ignore_ascii_case(name))
            .map(|&(_, action)| action),
        _ => None,
    }
}
