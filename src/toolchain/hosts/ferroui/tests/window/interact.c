// [FERROUI-CAPI-HOST] Drive the production window by button label through FerroUI's public ABI.
#include "ferroui.h"
#include <string.h>

static FerroHandle labelled(FerroHandle node, int64_t kind, int64_t property, const char *label) {
    const int64_t type = ferro_type_of(node);
    if (type == kind) {
        const char *content = ferro_get_cstr(node, property);
        if (content != NULL && strcmp(content, label) == 0 && ferro_retain(node) == FERRO_OK)
            return node;
    }
    if (type != ferro_type_stack_panel())
        return 0;
    const int64_t count = ferro_panel_child_count(node);
    for (int64_t i = 0; i < count; ++i) {
        FerroHandle child = ferro_panel_child(node, i);
        if (child == 0)
            return 0;
        FerroHandle found = labelled(child, kind, property, label);
        ferro_release(child);
        if (found != 0)
            return found;
    }
    return 0;
}

static FerroStatus find_in_window(FerroHandle window, int64_t kind, const char *property,
                                  const char *label, FerroHandle *found) {
    FerroHandle root = 0;
    FerroStatus status = ferro_get_handle(window, ferro_property_id("Content", -1), &root);
    if (status != FERRO_OK)
        return status;
    if (root == 0)
        return FERRO_NOT_FOUND;
    *found = labelled(root, kind, ferro_property_id(property, -1), label);
    ferro_release(root);
    return *found == 0 ? FERRO_NOT_FOUND : FERRO_OK;
}

FerroStatus journey_text(FerroHandle window, const char *text) {
    FerroHandle found = 0;
    FerroStatus status = find_in_window(window, ferro_type_text_block(), "Text", text, &found);
    return status == FERRO_OK ? ferro_release(found) : status;
}

FerroStatus journey_click(FerroHandle window, const char *label) {
    FerroHandle button = 0;
    FerroStatus status = find_in_window(window, ferro_type_button(), "Content", label, &button);
    if (status != FERRO_OK)
        return status;
    status = ferro_raise(button, ferro_event_id("Click", -1));
    ferro_release(button);
    return status;
}

FerroStatus journey_edit(FerroHandle window, const char *prompt, const char *value) {
    FerroHandle field = 0;
    FerroStatus status = find_in_window(window, ferro_type_text_box(), "PlaceholderText", prompt, &field);
    if (status != FERRO_OK)
        return status;
    status = ferro_set_str(field, ferro_property_id("Text", -1), value, -1);
    if (status == FERRO_OK)
        status = ferro_run_jobs();
    ferro_release(field);
    return status;
}
