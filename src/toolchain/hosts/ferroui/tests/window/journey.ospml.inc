
// [FERROUI-CAPI-HOST] Exercise the probe's installed dispatcher and reconcile an actual desktop window.
// @link: journey
extern journey_edit (window : int) (prompt : string) (value : string) -> int32
extern journey_text (window : int) (text : string) -> int32
extern journey_click (window : int) (label : string) -> int32

tally () = held.surfaceSession.sessionStore.counter.tally

// Posted work: the window's Closed event as FerroUI's next pump delivers it, so the host's loop steps before it ends.
closeSoon _ = ferroui::ferro_frame_dispatch (closing, 0, 0)

test ("desktop probe reconciles one titled window, answers each recorded Add and edit on its loop, and ends when the window closes", \() => ui::Runtime::checked (\() =>
    expect (begun 0 != 0, true)
    expect (watched () != 0, true)
    expect (looped () != 0, true)
    expect (answer (1, "", false), 1)
    expect (toInt (ferroui::ferro_app_init_hosted 0), 0)
    expect (hosted () != 0, true)
    expect (after (0, \() => 7), 7)
    expect (after (3, \() => 7), 3)
    expect (toInt (ferroui::ferro_frame_dispatcher delivered), 0)
    expect (begun 0, 0)
    expect (watched (), 0)
    expect (toInt (ferroui::ferro_app_pump 0), 0)
    window = ferroui::ferro_frame_find (0, 1)
    expect (window > 0, true)
    expect (ferroui::ferro_get_cstr_or (window, Ferro::property "Title", ""), "Osprey")
    expect (answer (4, "", false), 1)
    expect (answer (0, "", false), 1)
    expect (drained (), 0)
    expect (tally (), 0)
    expect (toInt (journey_text window "Count 0"), 0)
    forEachList ([1, 2, 3], \count =>
        expect (toInt (journey_click window "Add"), 0)
        expect (length pending, 1)
        expect (drained (), 0)
        expect (length pending, 0)
        expect (tally (), count)
        expect (toInt (journey_text window "Count ${count}"), 0)
        retained = ferroui::ferro_frame_find (0, 1)
        expect (retained, window)
        expect (toInt (ferroui::ferro_release retained), 0))
    forEachList (["first note", "🐦 café", ""], \value =>
        expect (toInt (journey_edit window "Type here" value), 0)
        expect (drained (), 0)
        expect (held.surfaceSession.sessionStore.note.memo, value)
        expect (toInt (journey_text window "Count 3"), 0))
    expect (ferroui::ferro_frame_dispatch (4, 0, 0), 0)
    expect (drained (), 1)
    expect (tally (), 3)
    expect (toInt (journey_text window "Count 3"), 0)
    expect (delivered (4, 0, 0), 0)
    expect (drained (), 1)
    expect (toInt (ferroui::ferro_post (closeSoon, 0)), 0)
    expect (looped (), 0)
    expect (length pending, 0)
    expect (ferroui::ferro_frame_dispatch (closing, 0, 0), 0)
    expect (drained (), closedStatus)
    // Events heard on one frame each reach their own control, though answering the first draws the next frame.
    expect (toInt (journey_click window "Add"), 0)
    expect (toInt (journey_edit window "Type here" "both"), 0)
    expect (toInt (journey_click window "Add"), 0)
    expect (length pending, 3)
    expect (drained (), 0)
    expect (tally (), 5)
    expect (held.surfaceSession.sessionStore.note.memo, "both")
    expect (toInt (journey_click window "Add"), 0)
    expect (drained (), 0)
    expect (tally (), 6)
    expect (answer (4, "", false), 1)
    // The window's close outlives whatever is heard after it, and a refused event leaves the application running.
    expect (ferroui::ferro_frame_dispatch (closing, 0, 0), 0)
    expect (delivered (4, 0, 0), 0)
    expect (drained (), closedStatus)
    expect (delivered (4, 0, 0), 0)
    expect (toInt (ferroui::ferro_post (closeSoon, 0)), 0)
    expect (looped (), 0)
    expect (length pending, 0)
    expect (toInt (ferroui::ferro_close window), 0)
    expect (looped (), 0)
    expect (length pending, 0)
    expect (toInt (ferroui::ferro_frame_clear 0), 0)
    expect (toInt (ferroui::ferro_release window), 0)))
