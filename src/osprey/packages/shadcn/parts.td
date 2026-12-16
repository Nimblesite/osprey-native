typeDiagram

# osprey namespace shadcn
# Generated from pinned shadcn@4.24.1 by tests/catalog_gen.ospml [SHADCN-TYPED]. Do not edit by hand.

union ComponentId {
    CompButton
    CompToggle
    CompBadge
    CompLabel
    CompSeparator
    CompInput
    CompTextarea
    CompCheckbox
    CompSwitch
    CompRadioGroup
    CompProgress
    CompSkeleton
    CompTabs
    CompAccordion
    CompSelect
    CompCard
    CompAlert
    CompPopover
    CompTooltip
    CompTable
    CompSonner
    CompDialog
    CompAlertDialog
    CompDropdownMenu
    CompContextMenu
}

union ButtonPart {
    ButtonRoot
    ButtonIcon
}

union TogglePart {
    ToggleRoot
    ToggleIcon
}

union BadgePart {
    BadgeRoot
    BadgeIcon
}

union InputPart {
    InputRoot
    InputPlaceholder
    InputSelection
    InputFileButton
}

union TextareaPart {
    TextareaRoot
    TextareaPlaceholder
}

union CheckboxPart {
    CheckboxRoot
    CheckboxIndicator
    CheckboxIndicatorIcon
}

union SwitchPart {
    SwitchRoot
    SwitchThumb
}

union RadioGroupPart {
    RadioGroupRoot
    RadioGroupItem
    RadioGroupIndicator
    RadioGroupIndicatorIcon
}

union ProgressPart {
    ProgressRoot
    ProgressIndicator
}

union TabsPart {
    TabsRoot
    TabsList
    TabsTrigger
    TabsTriggerIcon
    TabsTriggerLine
    TabsContent
}

union AccordionPart {
    AccordionRoot
    AccordionItem
    AccordionTrigger
    AccordionTriggerIcon
    AccordionContent
    AccordionContentBody
}

union SelectPart {
    SelectTrigger
    SelectValue
    SelectTriggerIcon
    SelectContent
    SelectViewport
    SelectGroup
    SelectLabel
    SelectItem
    SelectItemText
    SelectItemIndicator
    SelectItemIndicatorIcon
    SelectSeparator
    SelectScrollUpButton
    SelectScrollUpButtonIcon
    SelectScrollDownButton
    SelectScrollDownButtonIcon
}

union CardPart {
    CardRoot
    CardHeader
    CardTitle
    CardDescription
    CardAction
    CardContent
    CardFooter
}

union AlertPart {
    AlertRoot
    AlertIcon
    AlertTitle
    AlertDescription
    AlertDescriptionParagraph
}

union PopoverPart {
    PopoverContent
    PopoverHeader
    PopoverTitle
    PopoverDescription
}

union TooltipPart {
    TooltipContent
    TooltipArrow
}

union TablePart {
    TableContainer
    TableRoot
    TableCaption
    TableHeader
    TableBody
    TableFooter
    TableRow
    TableHead
    TableCell
    TableFooterRow
    TableFooterCell
    TableCheckbox
}

union SonnerPart {
    Toast
    ToastIcon
    ToastContent
    ToastTitle
    ToastDescription
    ToastCancel
    ToastAction
}

union DialogPart {
    DialogOverlay
    DialogContent
    DialogClose
    DialogCloseIcon
    DialogHeader
    DialogTitle
    DialogDescription
    DialogFooter
}

union AlertDialogPart {
    AlertDialogOverlay
    AlertDialogContent
    AlertDialogHeader
    AlertDialogMedia
    AlertDialogMediaIcon
    AlertDialogTitle
    AlertDialogDescription
    AlertDialogFooter
    AlertDialogCancel
    AlertDialogAction
}

union DropdownMenuPart {
    DropdownMenuContent
    DropdownMenuItem
    DropdownMenuItemIcon
    DropdownMenuShortcut
    DropdownMenuCheckboxItem
    DropdownMenuCheckboxItemIndicator
    DropdownMenuCheckboxItemIcon
    DropdownMenuRadioItem
    DropdownMenuRadioItemIndicator
    DropdownMenuRadioItemIcon
    DropdownMenuLabel
    DropdownMenuSeparator
    DropdownMenuSubTrigger
    DropdownMenuSubTriggerIcon
    DropdownMenuSubContent
}

union ContextMenuPart {
    ContextMenuContent
    ContextMenuItem
    ContextMenuItemIcon
    ContextMenuShortcut
    ContextMenuCheckboxItem
    ContextMenuCheckboxItemIndicator
    ContextMenuCheckboxItemIcon
    ContextMenuRadioItem
    ContextMenuRadioItemIndicator
    ContextMenuRadioItemIcon
    ContextMenuLabel
    ContextMenuSeparator
    ContextMenuSubTrigger
    ContextMenuSubTriggerIcon
    ContextMenuSubContent
}

union PartId {
    OfButton(ButtonPart)
    OfToggle(TogglePart)
    OfBadge(BadgePart)
    OfLabel
    OfSeparator
    OfInput(InputPart)
    OfTextarea(TextareaPart)
    OfCheckbox(CheckboxPart)
    OfSwitch(SwitchPart)
    OfRadioGroup(RadioGroupPart)
    OfProgress(ProgressPart)
    OfSkeleton
    OfTabs(TabsPart)
    OfAccordion(AccordionPart)
    OfSelect(SelectPart)
    OfCard(CardPart)
    OfAlert(AlertPart)
    OfPopover(PopoverPart)
    OfTooltip(TooltipPart)
    OfTable(TablePart)
    OfSonner(SonnerPart)
    OfDialog(DialogPart)
    OfAlertDialog(AlertDialogPart)
    OfDropdownMenu(DropdownMenuPart)
    OfContextMenu(ContextMenuPart)
}
