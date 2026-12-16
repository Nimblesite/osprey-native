typeDiagram

# osprey namespace shadcn
# osprey import shadcn::ButtonPart shadcn::TogglePart shadcn::BadgePart shadcn::InputPart shadcn::TextareaPart shadcn::CheckboxPart shadcn::SwitchPart shadcn::RadioGroupPart shadcn::ProgressPart shadcn::TabsPart shadcn::AccordionPart shadcn::SelectPart shadcn::CardPart shadcn::AlertPart shadcn::PopoverPart shadcn::TooltipPart shadcn::TablePart shadcn::SonnerPart shadcn::DialogPart shadcn::AlertDialogPart shadcn::DropdownMenuPart shadcn::ContextMenuPart
# Generated from pinned shadcn@4.24.1 by tests/catalog_gen.ospml [SHADCN-TYPED]. Do not edit by hand.

union ColourToken {
    TokenBackground
    TokenForeground
    TokenCard
    TokenCardForeground
    TokenPopover
    TokenPopoverForeground
    TokenPrimary
    TokenPrimaryForeground
    TokenSecondary
    TokenSecondaryForeground
    TokenMuted
    TokenMutedForeground
    TokenAccent
    TokenAccentForeground
    TokenDestructive
    TokenBorder
    TokenInput
    TokenRing
    TokenChart1
    TokenChart2
    TokenChart3
    TokenChart4
    TokenChart5
    TokenSidebar
    TokenSidebarForeground
    TokenSidebarPrimary
    TokenSidebarPrimaryForeground
    TokenSidebarAccent
    TokenSidebarAccentForeground
    TokenSidebarBorder
    TokenSidebarRing
}

union RadiusToken {
    RadiusSm
    RadiusMd
    RadiusLg
    RadiusXl
}

union ButtonVariant {
    ButtonDefault
    ButtonDestructive
    ButtonOutline
    ButtonSecondary
    ButtonGhost
    ButtonLink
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

union ToggleVariant {
    ToggleDefault
    ToggleOutline
}

union ToggleSize {
    ToggleSizeDefault
    ToggleSizeSm
    ToggleSizeLg
}

union BadgeVariant {
    BadgeDefault
    BadgeSecondary
    BadgeDestructive
    BadgeOutline
    BadgeGhost
    BadgeLink
}

union Orientation {
    Horizontal
    Vertical
}

union InputKind {
    InputText
    InputFile
}

union SwitchSize {
    SwitchSizeDefault
    SwitchSizeSm
}

union TabsVariant {
    TabsDefault
    TabsLine
}

union SelectSize {
    SelectSizeDefault
    SelectSizeSm
}

union SelectPosition {
    ItemAligned
    Popper
}

union Side {
    Bottom
    Top
    Left
    Right
}

union AlertVariant {
    AlertDefault
    AlertDestructive
}

union AlertDialogSize {
    AlertDialogSizeDefault
    AlertDialogSizeSm
}

union MenuVariant {
    MenuDefault
    MenuDestructive
}

union PropValue {
    ButtonVariantIs(ButtonVariant)
    ButtonSizeIs(ButtonSize)
    IconIs(Bool)
    ToggleVariantIs(ToggleVariant)
    ToggleSizeIs(ToggleSize)
    BadgeVariantIs(BadgeVariant)
    AsChildIs(Bool)
    OrientationIs(Orientation)
    InputKindIs(InputKind)
    SwitchSizeIs(SwitchSize)
    TabsVariantIs(TabsVariant)
    LastIs(Bool)
    SelectSizeIs(SelectSize)
    PlaceholderIs(Bool)
    SelectPositionIs(SelectPosition)
    SideIs(Side)
    ActionIs(Bool)
    BorderIs(Bool)
    AlertVariantIs(AlertVariant)
    CheckboxIs(Bool)
    AlertDialogSizeIs(AlertDialogSize)
    MediaIs(Bool)
    MenuVariantIs(MenuVariant)
    InsetIs(Bool)
}

union Element {
    Button {
        part: ButtonPart
        variant: ButtonVariant
        size: ButtonSize
        icon: Bool
    }
    Toggle {
        part: TogglePart
        variant: ToggleVariant
        size: ToggleSize
    }
    Badge {
        part: BadgePart
        variant: BadgeVariant
        asChild: Bool
    }
    Label
    Separator {
        orientation: Orientation
    }
    Input {
        part: InputPart
        kind: InputKind
    }
    Textarea {
        part: TextareaPart
    }
    Checkbox {
        part: CheckboxPart
    }
    Switch {
        part: SwitchPart
        size: SwitchSize
    }
    RadioGroup {
        part: RadioGroupPart
    }
    Progress {
        part: ProgressPart
    }
    Skeleton
    Tabs {
        part: TabsPart
        variant: TabsVariant
        orientation: Orientation
    }
    Accordion {
        part: AccordionPart
        last: Bool
    }
    Select {
        part: SelectPart
        size: SelectSize
        placeholder: Bool
        position: SelectPosition
        side: Side
    }
    Card {
        part: CardPart
        action: Bool
        border: Bool
    }
    Alert {
        part: AlertPart
        variant: AlertVariant
        icon: Bool
    }
    Popover {
        part: PopoverPart
        side: Side
    }
    Tooltip {
        part: TooltipPart
        side: Side
    }
    Table {
        part: TablePart
        last: Bool
        checkbox: Bool
    }
    Sonner {
        part: SonnerPart
    }
    Dialog {
        part: DialogPart
    }
    AlertDialog {
        part: AlertDialogPart
        size: AlertDialogSize
        media: Bool
    }
    DropdownMenu {
        part: DropdownMenuPart
        variant: MenuVariant
        inset: Bool
        side: Side
    }
    ContextMenu {
        part: ContextMenuPart
        variant: MenuVariant
        inset: Bool
        side: Side
    }
}
