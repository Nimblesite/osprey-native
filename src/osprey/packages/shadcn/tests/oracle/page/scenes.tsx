// Every component, part, prop and app-owned state of the pinned shadcn release [SHADCN-COMPONENTS].
import * as React from "react"
import { createRoot } from "react-dom/client"
import { flushSync } from "react-dom"
import { ArrowRight } from "lucide-react"
import { toast } from "sonner"
import { pictured, room } from "./pictures"
import * as Ui from "@/registry/new-york-v4/ui/all"

type Props = Record<string, string>
type Scene = { component: string; props: Props; apps: string[][]; hosts: string[]; primary: string; narrow?: boolean; draw: (p: Props, has: (s: string) => boolean) => React.ReactNode }

const pointer = ["", "hover", "hover,pressed", "focus-visible", "hover,focus-visible", "hover,pressed,focus-visible"]
const still = [""]
const none = [[]] as string[][]
const form = [[], ["invalid"], ["disabled"], ["invalid", "disabled"]]
const chosen = [[], ["selected"], ["invalid"], ["selected", "invalid"], ["disabled"], ["selected", "disabled"]]
const menuItem = [[], ["disabled"]]

const every = (axes: Record<string, string[]>): Props[] =>
  Object.entries(axes).reduce<Props[]>((all, [name, values]) => all.flatMap(p => values.map(v => ({ ...p, [name]: v }))), [{}])

const yes = ["false", "true"]
const aria = (has: (s: string) => boolean) => (has("invalid") ? { "aria-invalid": true } : {}) as object
// A size named for an icon holds an icon and nothing else.
const iconic = (p: Props) => p.size?.startsWith("icon") ?? false
const usable = (p: Props) => !iconic(p) || p.icon === "true"
const scenes: Scene[] = []
// Measuring wants each part alone; a picture wants the component as an app uses it.
const measuring = new URLSearchParams(location.search).get("mode") === "measure"
const drawnAs = (component: string, primary: string): Scene["draw"] | undefined => {
  const picture = measuring ? undefined : pictured(component, primary)
  return picture && ((p, has) => picture({ ...p, kind: primary.slice(component.length + 1) }, has))
}
const add = (component: string, primary: string, axes: Record<string, string[]>, apps: string[][], hosts: string[], draw: Scene["draw"], narrow = false) =>
  // Sizes and icons never change what a state does, so only the first of each meets every state.
  every(axes).filter(usable).filter(p => measuring || p.last !== "true").forEach(props => {
    const plain = ["size", "icon"].every(axis => !axes[axis] || props[axis] === axes[axis][0])
    scenes.push({ component, primary, props, apps: plain ? apps : apps.filter(a => a.length === 0 || a[0] === "selected" && a.length === 1), hosts: plain ? hosts : still, draw: drawnAs(component, primary) ?? draw, narrow })
  })

const any = Ui as any
const on = (p: Props, name: string) => p[name] === "true"

add("button", "button", { variant: ["default", "destructive", "outline", "secondary", "ghost", "link"], size: ["default", "xs", "sm", "lg", "icon", "icon-xs", "icon-sm", "icon-lg"], icon: yes }, form, pointer,
  (p, has) => <Ui.Button variant={p.variant as never} size={p.size as never} disabled={has("disabled")} aria-label={iconic(p) ? "Continue" : undefined} {...aria(has)}>{on(p, "icon") && <ArrowRight />}{!iconic(p) && "Continue"}</Ui.Button>)

add("toggle", "toggle", { variant: ["default", "outline"], size: ["default", "sm", "lg"] }, chosen, pointer,
  (p, has) => <Ui.Toggle variant={p.variant as never} size={p.size as never} pressed={has("selected")} disabled={has("disabled")} {...aria(has)}><ArrowRight />Follow</Ui.Toggle>)

add("badge", "badge", { variant: ["default", "secondary", "destructive", "outline", "ghost", "link"], asChild: yes }, [[], ["invalid"]], pointer,
  (p, has) => <Ui.Badge variant={p.variant as never} asChild={on(p, "asChild")} {...aria(has)}>{on(p, "asChild") ? <a href="#x"><ArrowRight />New</a> : <><ArrowRight />New</>}</Ui.Badge>)

add("label", "label", {}, [[], ["disabled"]], still, (_, has) => <><input className="peer" disabled={has("disabled")} /><Ui.Label>Name</Ui.Label></>)
add("separator", "separator", { orientation: ["horizontal", "vertical"] }, none, still, p => <Ui.Separator orientation={p.orientation as never} />)
add("skeleton", "skeleton", {}, none, still, () => <Ui.Skeleton />)
add("progress", "progress", {}, none, still, () => <Ui.Progress value={40} />)

add("card", "card", { action: yes, border: yes }, none, still, p => <Ui.Card><Ui.CardHeader className={on(p, "border") ? "border-b" : ""}><Ui.CardTitle>Team plan</Ui.CardTitle><Ui.CardDescription>Billed every month, cancel any time.</Ui.CardDescription>{on(p, "action") && <Ui.CardAction>Change</Ui.CardAction>}</Ui.CardHeader><Ui.CardContent>Five people share this workspace.</Ui.CardContent><Ui.CardFooter className={on(p, "border") ? "border-t" : ""}>Renews on 1 March</Ui.CardFooter></Ui.Card>)
add("alert", "alert", { variant: ["default", "destructive"], icon: yes }, none, still, p => <Ui.Alert variant={p.variant as never}>{on(p, "icon") && <ArrowRight />}<Ui.AlertTitle>Payment failed</Ui.AlertTitle><Ui.AlertDescription>Your card was declined.<p>Check its number and try again.</p></Ui.AlertDescription></Ui.Alert>)

add("input", "input", { type: ["text", "file"] }, form, pointer, (p, has) => <Ui.Input type={p.type} placeholder="Name" disabled={has("disabled")} {...aria(has)} />, true)
add("textarea", "textarea", {}, form, pointer, (_, has) => <Ui.Textarea placeholder="Name" disabled={has("disabled")} {...aria(has)} />, true)
add("checkbox", "checkbox", {}, chosen, pointer, (_, has) => <Ui.Checkbox checked={has("selected")} disabled={has("disabled")} {...aria(has)} />)
add("switch", "switch", { size: ["default", "sm"] }, chosen, pointer, (p, has) => <Ui.Switch size={p.size as never} checked={has("selected")} disabled={has("disabled")} {...aria(has)} />)
add("radio-group", "radio-group-item", {}, chosen, pointer, (_, has) => <Ui.RadioGroup value={has("selected") ? "a" : ""}><Ui.RadioGroupItem value="a" disabled={has("disabled")} {...aria(has)} /></Ui.RadioGroup>)

add("select", "select-trigger", { size: ["default", "sm"], placeholder: yes }, [...form, ["open"]], pointer,
  (p, has) => <Ui.Select open={has("open")} value={on(p, "placeholder") ? "" : "a"} disabled={has("disabled")}><Ui.SelectTrigger size={p.size as never} {...aria(has)}><Ui.SelectValue placeholder="Pick a fruit">{on(p, "placeholder") ? undefined : "Apple"}</Ui.SelectValue></Ui.SelectTrigger></Ui.Select>)
add("select", "select-item", { position: ["item-aligned", "popper"] }, [[], ["selected"], ["disabled"]], ["", "hover", "focus-visible"],
  (p, has) => <Ui.Select open value={has("selected") ? "a" : "b"}><Ui.SelectTrigger><Ui.SelectValue /></Ui.SelectTrigger><Ui.SelectContent position={p.position as never}><Ui.SelectGroup><Ui.SelectLabel>Fruit</Ui.SelectLabel><Ui.SelectItem value="a" disabled={has("disabled")}>Apple</Ui.SelectItem></Ui.SelectGroup><Ui.SelectSeparator /></Ui.SelectContent></Ui.Select>)

add("tabs", "tabs-trigger", { variant: ["default", "line"], orientation: ["horizontal", "vertical"] }, [[], ["selected"], ["disabled"]], pointer,
  (p, has) => <Ui.Tabs orientation={p.orientation as never} value={has("selected") ? "a" : "b"}><Ui.TabsList variant={p.variant as never}><Ui.TabsTrigger value="a" disabled={has("disabled")}><ArrowRight />Account</Ui.TabsTrigger></Ui.TabsList><Ui.TabsContent value="a" forceMount>Change your name and email here.</Ui.TabsContent></Ui.Tabs>)
add("accordion", "accordion-trigger", { last: yes }, [[], ["open"], ["disabled"]], pointer,
  (p, has) => <Ui.Accordion type="single" collapsible value={has("open") ? "a" : ""}><Ui.AccordionItem value="a"><Ui.AccordionTrigger disabled={has("disabled")}>Is it accessible?</Ui.AccordionTrigger><Ui.AccordionContent forceMount>Yes, from the keyboard and by voice.</Ui.AccordionContent></Ui.AccordionItem>{!on(p, "last") && <div />}</Ui.Accordion>)

add("dialog", "dialog-close", {}, none, pointer, () => <Ui.Dialog open><Ui.DialogContent><Ui.DialogHeader><Ui.DialogTitle>Edit profile</Ui.DialogTitle><Ui.DialogDescription>Change your name, then save it.</Ui.DialogDescription></Ui.DialogHeader><Ui.DialogFooter>Nothing is saved yet</Ui.DialogFooter></Ui.DialogContent></Ui.Dialog>, true)
add("alert-dialog", "alert-dialog-content", { size: ["default", "sm"], media: yes }, none, still,
  p => <Ui.AlertDialog open><Ui.AlertDialogContent size={p.size as never}><Ui.AlertDialogHeader>{on(p, "media") && <Ui.AlertDialogMedia><ArrowRight /></Ui.AlertDialogMedia>}<Ui.AlertDialogTitle>Delete this project?</Ui.AlertDialogTitle><Ui.AlertDialogDescription>Its files go too, and this cannot be undone.</Ui.AlertDialogDescription></Ui.AlertDialogHeader><Ui.AlertDialogFooter><Ui.AlertDialogCancel>Cancel</Ui.AlertDialogCancel><Ui.AlertDialogAction>Delete</Ui.AlertDialogAction></Ui.AlertDialogFooter></Ui.AlertDialogContent></Ui.AlertDialog>, true)

const menus: [string, string, React.ComponentType<any>][] = [["dropdown-menu", "DropdownMenu", Ui.DropdownMenu], ["context-menu", "ContextMenu", Ui.ContextMenu]]
for (const [component, name, Root] of menus) {
  const C = (part: string) => any[name + part] as React.ComponentType<any>
  const [Trigger, Content, Item, Check, Radios, Radio, Label, Line, Short, Sub, SubTrigger, SubContent] = ["Trigger", "Content", "Item", "CheckboxItem", "RadioGroup", "RadioItem", "Label", "Separator", "Shortcut", "Sub", "SubTrigger", "SubContent"].map(C)
  const frame = (kids: React.ReactNode) => component === "dropdown-menu"
    ? <Root open modal={false}><Trigger>Menu</Trigger><Content>{kids}</Content></Root>
    : <Root modal={false}><Trigger>Menu</Trigger><Content>{kids}</Content></Root>
  const menuHosts = ["", "hover", "focus-visible"]
  add(component, `${component}-item`, { variant: ["default", "destructive"], inset: yes }, menuItem, menuHosts,
    (p, has) => frame(<Item variant={p.variant} inset={on(p, "inset") || undefined} disabled={has("disabled")}><ArrowRight />Profile<Short>⌘P</Short></Item>))
  add(component, `${component}-checkbox-item`, {}, [[], ["selected"], ["disabled"], ["selected", "disabled"]], menuHosts, (_, has) => frame(<Check checked={has("selected")} disabled={has("disabled")}>Status bar</Check>))
  add(component, `${component}-radio-item`, {}, [[], ["selected"], ["disabled"], ["selected", "disabled"]], menuHosts, (_, has) => frame(<Radios value={has("selected") ? "a" : ""}><Radio value="a" disabled={has("disabled")}>Top</Radio></Radios>))
  add(component, `${component}-sub-trigger`, { inset: yes }, [[], ["open"]], menuHosts, (p, has) => frame(<Sub open={has("open")}><SubTrigger inset={on(p, "inset") || undefined}>More tools</SubTrigger><SubContent>Developer tools</SubContent></Sub>))
  // A menu's pictures have its label in them already.
  if (measuring) add(component, `${component}-label`, { inset: yes }, none, still, p => frame(<><Label inset={on(p, "inset") || undefined}>My account</Label><Line /></>))
}

add("popover", "popover-content", {}, none, still, () => <Ui.Popover open><Ui.PopoverAnchor /><Ui.PopoverContent><Ui.PopoverHeader><Ui.PopoverTitle>Dimensions</Ui.PopoverTitle><Ui.PopoverDescription>Set the size of the layer.</Ui.PopoverDescription></Ui.PopoverHeader></Ui.PopoverContent></Ui.Popover>)
add("tooltip", "tooltip-content", {}, none, still, () => <Ui.TooltipProvider><Ui.Tooltip open><Ui.TooltipTrigger>Save</Ui.TooltipTrigger><Ui.TooltipContent>Save this page</Ui.TooltipContent></Ui.Tooltip></Ui.TooltipProvider>)
add("table", "table-row", { last: yes, checkbox: yes }, [[], ["selected"], ["open"]], ["", "hover"],
  (p, has) => { const box = on(p, "checkbox") ? <Ui.Checkbox /> : "INV001"; const cell = <Ui.TableCell>{box}{has("open") && <i aria-expanded="true" />}</Ui.TableCell>; return <Ui.Table><Ui.TableCaption>Your recent invoices</Ui.TableCaption><Ui.TableHeader><tr><Ui.TableHead>{on(p, "checkbox") ? box : "Invoice"}</Ui.TableHead></tr></Ui.TableHeader><Ui.TableBody><Ui.TableRow data-state={has("selected") ? "selected" : undefined}>{cell}</Ui.TableRow>{!on(p, "last") && <tr />}</Ui.TableBody><Ui.TableFooter><Ui.TableRow>{cell}</Ui.TableRow>{!on(p, "last") && <tr />}</Ui.TableFooter></Ui.Table> })
add("sonner", "toast-action", {}, none, ["", "hover", "focus-visible"], () => <Ui.Toaster />)

const root = createRoot(document.getElementById("stage")!)
;(window as any).oracle = {
  list: () => scenes.map(({ component, props, apps, hosts, primary, narrow }) => ({ component, props, apps, hosts, primary, narrow })),
  async show(index: number, app: string[], dark: boolean) {
    document.documentElement.classList.toggle("dark", dark)
    document.documentElement.style.colorScheme = dark ? "dark" : "light"
    const scene = scenes[index]
    if (!measuring) document.getElementById("stage")!.style.width = `${(room[scene.component] ?? 320) + 32}px`
    flushSync(() => root.render(null))
    toast.dismiss()
    flushSync(() => root.render(<React.Fragment key={Math.random()}>{scene.draw(scene.props, s => app.includes(s))}</React.Fragment>))
    if (scene.component === "context-menu") document.querySelector('[data-slot="context-menu-trigger"]')!.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, clientX: 50, clientY: 50 }))
    if (scene.component === "sonner") toast.success("Event created", { description: "Sunday at 9:00", duration: Infinity, action: { label: "Undo", onClick() {} }, cancel: { label: "Dismiss", onClick() {} } })
    await new Promise(r => setTimeout(r, scene.component === "sonner" ? 700 : 30))
    ;(document.activeElement as HTMLElement | null)?.blur()
  },
}
