typeDiagram

# osprey namespace shadcn_ui
# Generated from pinned shadcn e6e247e8 by tests/emit_base.ospml [SHADCN-TYPED]. Do not edit by hand.

union AlertDialogSize {
    AlertDialogSizeDefault
    AlertDialogSizeSm
}

union AlertVariant {
    AlertVariantDefault
    AlertVariantDestructive
}

union AttachmentSize {
    AttachmentSizeDefault
    AttachmentSizeSm
    AttachmentSizeXs
}

union AttachmentOrientation {
    AttachmentOrientationHorizontal
    AttachmentOrientationVertical
}

union AttachmentMediaVariant {
    AttachmentMediaVariantIcon
    AttachmentMediaVariantImage
}

union AttachmentState {
    AttachmentStateIdle
    AttachmentStateUploading
    AttachmentStateProcessing
    AttachmentStateError
    AttachmentStateDone
}

union AvatarSize {
    AvatarSizeDefault
    AvatarSizeSm
    AvatarSizeLg
}

union BadgeVariant {
    BadgeVariantDefault
    BadgeVariantSecondary
    BadgeVariantDestructive
    BadgeVariantOutline
    BadgeVariantGhost
    BadgeVariantLink
}

union BubbleVariant {
    BubbleVariantDefault
    BubbleVariantSecondary
    BubbleVariantMuted
    BubbleVariantTinted
    BubbleVariantOutline
    BubbleVariantGhost
    BubbleVariantDestructive
}

union BubbleReactionsSide {
    BubbleReactionsSideTop
    BubbleReactionsSideBottom
}

union BubbleReactionsAlign {
    BubbleReactionsAlignStart
    BubbleReactionsAlignEnd
}

union ButtonGroupOrientation {
    ButtonGroupOrientationHorizontal
    ButtonGroupOrientationVertical
}

union ButtonVariant {
    ButtonVariantDefault
    ButtonVariantOutline
    ButtonVariantSecondary
    ButtonVariantGhost
    ButtonVariantDestructive
    ButtonVariantLink
}

union ButtonSize {
    ButtonSizeDefault
    ButtonSizeXs
    ButtonSizeSm
    ButtonSizeLg
    ButtonSizeIcon
    ButtonSizeIconXs
    ButtonSizeIconSm
    ButtonSizeIconLg
}

union CardSize {
    CardSizeDefault
    CardSizeSm
}

union CodeBlockVariant {
    CodeBlockVariantDefault
    CodeBlockVariantDestructive
}

union CodeBlockLineVariant {
    CodeBlockLineVariantDefault
    CodeBlockLineVariantAdded
    CodeBlockLineVariantRemoved
    CodeBlockLineVariantHighlighted
}

union ContextMenuItemVariant {
    ContextMenuItemVariantDefault
    ContextMenuItemVariantDestructive
}

union DropdownMenuItemVariant {
    DropdownMenuItemVariantDefault
    DropdownMenuItemVariantDestructive
}

union EmptyMediaVariant {
    EmptyMediaVariantDefault
    EmptyMediaVariantIcon
}

union FieldOrientation {
    FieldOrientationVertical
    FieldOrientationHorizontal
    FieldOrientationResponsive
}

union FieldLegendVariant {
    FieldLegendVariantLegend
    FieldLegendVariantLabel
}

union InputGroupAddonAlign {
    InputGroupAddonAlignInlineStart
    InputGroupAddonAlignInlineEnd
    InputGroupAddonAlignBlockStart
    InputGroupAddonAlignBlockEnd
}

union InputGroupButtonSize {
    InputGroupButtonSizeXs
    InputGroupButtonSizeSm
    InputGroupButtonSizeIconXs
    InputGroupButtonSizeIconSm
}

union ItemVariant {
    ItemVariantDefault
    ItemVariantOutline
    ItemVariantMuted
}

union ItemSize {
    ItemSizeDefault
    ItemSizeSm
    ItemSizeXs
}

union ItemMediaVariant {
    ItemMediaVariantDefault
    ItemMediaVariantIcon
    ItemMediaVariantImage
}

union MarkerVariant {
    MarkerVariantDefault
    MarkerVariantSeparator
    MarkerVariantBorder
}

union MenubarItemVariant {
    MenubarItemVariantDefault
    MenubarItemVariantDestructive
}

union MessageScrollerDirection {
    MessageScrollerDirectionStart
    MessageScrollerDirectionEnd
}

union MessageAlign {
    MessageAlignStart
    MessageAlignEnd
}

union NativeSelectSize {
    NativeSelectSizeDefault
    NativeSelectSizeSm
}

union SelectTriggerSize {
    SelectTriggerSizeDefault
    SelectTriggerSizeSm
}

union SheetSide {
    SheetSideTop
    SheetSideRight
    SheetSideBottom
    SheetSideLeft
}

union SidebarMenuButtonVariant {
    SidebarMenuButtonVariantDefault
    SidebarMenuButtonVariantOutline
}

union SidebarMenuButtonSize {
    SidebarMenuButtonSizeDefault
    SidebarMenuButtonSizeSm
    SidebarMenuButtonSizeLg
}

union SidebarSide {
    SidebarSideLeft
    SidebarSideRight
}

union SidebarVariant {
    SidebarVariantSidebar
    SidebarVariantFloating
    SidebarVariantInset
}

union SidebarCollapsible {
    SidebarCollapsibleOffcanvas
    SidebarCollapsibleIcon
    SidebarCollapsibleNone
}

union SwitchSize {
    SwitchSizeDefault
    SwitchSizeSm
}

union TabsListVariant {
    TabsListVariantDefault
    TabsListVariantLine
}

union ToggleVariant {
    ToggleVariantDefault
    ToggleVariantOutline
}

union ToggleSize {
    ToggleSizeDefault
    ToggleSizeSm
    ToggleSizeLg
}

union TraceStatus {
    TraceStatusRunning
    TraceStatusError
    TraceStatusPending
}

union BaseProp {
    PropAlertDialogSize(AlertDialogSize)
    PropAlertVariant(AlertVariant)
    PropAttachmentSize(AttachmentSize)
    PropAttachmentOrientation(AttachmentOrientation)
    PropAttachmentMediaVariant(AttachmentMediaVariant)
    PropAttachmentState(AttachmentState)
    PropAvatarSize(AvatarSize)
    PropBadgeVariant(BadgeVariant)
    PropBubbleVariant(BubbleVariant)
    PropBubbleReactionsSide(BubbleReactionsSide)
    PropBubbleReactionsAlign(BubbleReactionsAlign)
    PropButtonGroupOrientation(ButtonGroupOrientation)
    PropButtonVariant(ButtonVariant)
    PropButtonSize(ButtonSize)
    PropCardSize(CardSize)
    PropCodeBlockVariant(CodeBlockVariant)
    PropCodeBlockLineVariant(CodeBlockLineVariant)
    PropContextMenuItemVariant(ContextMenuItemVariant)
    PropDropdownMenuItemVariant(DropdownMenuItemVariant)
    PropEmptyMediaVariant(EmptyMediaVariant)
    PropFieldOrientation(FieldOrientation)
    PropFieldLegendVariant(FieldLegendVariant)
    PropInputGroupAddonAlign(InputGroupAddonAlign)
    PropInputGroupButtonSize(InputGroupButtonSize)
    PropItemVariant(ItemVariant)
    PropItemSize(ItemSize)
    PropItemMediaVariant(ItemMediaVariant)
    PropMarkerVariant(MarkerVariant)
    PropMenubarItemVariant(MenubarItemVariant)
    PropMessageScrollerDirection(MessageScrollerDirection)
    PropMessageAlign(MessageAlign)
    PropNativeSelectSize(NativeSelectSize)
    PropSelectTriggerSize(SelectTriggerSize)
    PropSheetSide(SheetSide)
    PropSidebarMenuButtonVariant(SidebarMenuButtonVariant)
    PropSidebarMenuButtonSize(SidebarMenuButtonSize)
    PropSidebarSide(SidebarSide)
    PropSidebarVariant(SidebarVariant)
    PropSidebarCollapsible(SidebarCollapsible)
    PropSwitchSize(SwitchSize)
    PropTabsListVariant(TabsListVariant)
    PropToggleVariant(ToggleVariant)
    PropToggleSize(ToggleSize)
    PropTraceStatus(TraceStatus)
}
