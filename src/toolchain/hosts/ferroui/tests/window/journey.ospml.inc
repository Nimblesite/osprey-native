
// [FERROUI-CAPI-HOST] Exercise the probe's installed dispatcher and reconcile an actual desktop window.
// @link: journey
extern journey_edit (window : int) (prompt : string) (value : string) -> int32
extern journey_text (window : int) (text : string) -> int32
extern journey_click (window : int) (label : string) -> int32

extern ferro_app_init_hosted (flags : int) -> int32
extern ferro_app_pump (milliseconds : int) -> int32
extern ferro_frame_find (root : int) (key : int) -> int
extern ferro_frame_dispatch (tag : int) (sender : int) (arg : int) -> int
extern ferro_get_cstr (object : int) (property : int) -> string
extern ferro_release (object : int) -> int32
extern ferro_frame_clear (root : int) -> int32

tally () = hosted.hostedSurface.surfaceSession.sessionStore.counter.tally

test ("desktop probe reconciles one titled window and routes repeated Add actions", \() => ui::Runtime::guarded (\() =>
    expect (begun 0 != 0, true)
    expect (length hosted.hostedIssued, 0)
    expect (toInt (ferro_app_init_hosted 0), 0)
    expect (toInt (ferro_frame_dispatcher delivered), 0)
    expect (begun 0, 0)
    expect (toInt (ferro_app_pump 0), 0)
    window = ferro_frame_find 0 1
    expect (window > 0, true)
    expect (ferro_get_cstr window (Ferro::property "Title"), "Osprey")
    expect (length hosted.hostedIssued, 3)
    expect (tally (), 0)
    expect (toInt (journey_text window "Count 0"), 0)
    forEachList ([1, 2, 3], \count =>
        expect (toInt (journey_click window "Add"), 0)
        expect (tally (), count)
        expect (toInt (journey_text window "Count ${count}"), 0)
        retained = ferro_frame_find 0 1
        expect (retained, window)
        expect (toInt (ferro_release retained), 0))
    forEachList (["first note", "🐦 café", ""], \value =>
        expect (toInt (journey_edit window "Type here" value), 0)
        expect (hosted.hostedSurface.surfaceSession.sessionStore.note.memo, value)
        expect (toInt (journey_text window "Count 3"), 0))
    expect (ferro_frame_dispatch 4 0 0, 1)
    expect (tally (), 3)
    expect (toInt (journey_text window "Count 3"), 0)
    expect (toInt (ferro_frame_clear 0), 0)
    expect (toInt (ferro_release window), 0)))
