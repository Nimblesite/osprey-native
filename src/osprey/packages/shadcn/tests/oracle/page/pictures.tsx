// What each golden shows [SHADCN-COMPONENTS]: the component as an app uses it, with the labels, neighbours and contents it lives
// among. `scenes.tsx` measures each part on its own. `id="subject"` marks the control that wears the view's state.
import * as React from "react"
import { ArrowUpRight, BadgeCheck, Bookmark, CircleAlert, CreditCard, LogOut, Trash2, User } from "lucide-react"
import * as Ui from "@/registry/new-york-v4/ui/all"

type Draw = (p: Record<string, string>, has: (s: string) => boolean) => React.ReactNode
type Kids = { children?: React.ReactNode }

const any = Ui as any
const on = (p: Record<string, string>, name: string) => p[name] === "true"
const aria = (has: (s: string) => boolean) => (has("invalid") ? { "aria-invalid": true } : {}) as object
const subject = { id: "subject" }

// The app's own layout, which no design system draws: inline, so it stays when upstream's classes go.
const Column = ({ gap = 8, children }: Kids & { gap?: number }) => <div style={{ display: "flex", flexDirection: "column", gap }}>{children}</div>
const Line = ({ gap = 8, children }: Kids & { gap?: number }) => <div style={{ display: "flex", alignItems: "center", gap }}>{children}</div>
const Note = ({ bad, children }: Kids & { bad?: boolean }) => <p style={{ margin: 0, font: "14px/20px ui-sans-serif, system-ui, sans-serif", color: `var(--${bad ? "destructive" : "muted-foreground"})` }}>{children}</p>

// A field says what it wants, and in words what is wrong with it.
const Field = ({ name, wrong, children }: Kids & { name: string; wrong?: string }) => <Column><Ui.Label>{name}</Ui.Label>{children}{wrong && <Note bad>{wrong}</Note>}</Column>
const Choice = ({ name, children }: Kids & { name: string }) => <Line>{children}<Ui.Label>{name}</Ui.Label></Line>

const invoices = [["INV001", "Paid", "Credit card", "$250.00"], ["INV002", "Pending", "PayPal", "$150.00"], ["INV003", "Unpaid", "Bank transfer", "$350.00"]]
const questions = [
  ["Is it accessible?", "Yes. It follows the WAI-ARIA design pattern."],
  ["Is it styled?", "Yes. Its styles match the other components."],
  ["Is it animated?", "Yes, unless the reader prefers less motion."],
]
const sections = [["account", "Account", User, "Change your name and email here."], ["password", "Password", BadgeCheck, "Change your password here."], ["billing", "Billing", CreditCard, "See your plan and invoices here."]] as const

const menu = (name: string, Root: React.ComponentType<any>): Draw => (p, has) => {
  const [Trigger, Content, Item, Check, Radios, Radio, Label, Rule, Short, Sub, SubTrigger, SubContent] = ["Trigger", "Content", "Item", "CheckboxItem", "RadioGroup", "RadioItem", "Label", "Separator", "Shortcut", "Sub", "SubTrigger", "SubContent"].map(c => any[name + c] as React.ComponentType<any>)
  const kind = p.kind
  const inset = on(p, "inset") || undefined
  const mine = (part: string) => (kind === part ? { ...subject, disabled: has("disabled") } : {})
  const red = p.variant === "destructive"
  const body = {
    item: <><Label inset={inset}>My account</Label><Rule />{!red && <Item {...mine("item")} inset={inset}><User />Profile<Short>⌘P</Short></Item>}<Item inset={inset}><CreditCard />Billing<Short>⌘B</Short></Item><Rule /><Item {...(red ? mine("item") : {})} variant={p.variant} inset={inset}><LogOut />Log out<Short>⌘Q</Short></Item></>,
    "checkbox-item": <><Label>Appearance</Label><Rule /><Check {...mine("checkbox-item")} checked={has("selected")}>Status bar</Check><Check checked>Activity bar</Check><Check checked={false}>Panel</Check></>,
    "radio-item": <><Label>Panel position</Label><Rule /><Radios value={has("selected") ? "top" : "bottom"}><Radio {...mine("radio-item")} value="top">Top</Radio><Radio value="bottom">Bottom</Radio><Radio value="right">Right</Radio></Radios></>,
    "sub-trigger": <><Item inset={inset}>New tab<Short>⌘T</Short></Item><Sub open={has("open")}><SubTrigger {...(kind === "sub-trigger" ? subject : {})} inset={inset}>More tools</SubTrigger><SubContent><Item>Save page as…</Item><Item>Developer tools</Item></SubContent></Sub><Rule /><Item inset={inset}>Print<Short>⌘P</Short></Item></>,
  }[kind]
  return name === "DropdownMenu"
    ? <Root open modal={false}><Trigger asChild><Ui.Button variant="outline">Open</Ui.Button></Trigger><Content>{body}</Content></Root>
    : <Root modal={false}><Trigger><span style={{ display: "flex", width: 300, height: 120, boxSizing: "border-box", paddingTop: 6, justifyContent: "center", border: "1px dashed var(--border)", borderRadius: 8, font: "14px/20px ui-sans-serif, system-ui, sans-serif" }}>Right-click here</span></Trigger><Content>{body}</Content></Root>
}

const fruit = (position: string, banana: object) => <Ui.SelectContent position={position as never}><Ui.SelectGroup><Ui.SelectLabel>Fruit</Ui.SelectLabel><Ui.SelectItem value="apple">Apple</Ui.SelectItem><Ui.SelectItem {...banana} value="banana">Banana</Ui.SelectItem><Ui.SelectItem value="cherry">Cherry</Ui.SelectItem></Ui.SelectGroup><Ui.SelectSeparator /><Ui.SelectGroup><Ui.SelectLabel>Vegetables</Ui.SelectLabel><Ui.SelectItem value="carrot">Carrot</Ui.SelectItem><Ui.SelectItem value="leek">Leek</Ui.SelectItem></Ui.SelectGroup></Ui.SelectContent>

const pictures: Record<string, Draw> = {
  badge: (p, has) => { const link = on(p, "asChild"); return <Ui.Badge variant={p.variant as never} asChild={link} {...aria(has)}>{link ? <a href="#x">Read more<ArrowUpRight /></a> : <><BadgeCheck />Verified</>}</Ui.Badge> },
  toggle: (p, has) => <Ui.Toggle variant={p.variant as never} size={p.size as never} pressed={has("selected")} disabled={has("disabled")} {...aria(has)}><Bookmark />Bookmark</Ui.Toggle>,
  label: (_, has) => <Line><Ui.Checkbox className="peer" disabled={has("disabled")} /><Ui.Label {...subject}>Accept the terms and conditions</Ui.Label></Line>,
  separator: p => p.orientation === "horizontal"
    ? <Column gap={16}><Column gap={4}><Ui.Label>Osprey primitives</Ui.Label><Note>A component library with no look of its own.</Note></Column><Ui.Separator /><Note>Docs, source and releases</Note></Column>
    : <div style={{ display: "flex", height: 20, alignItems: "center", gap: 16 }}><Note>Blog</Note><Ui.Separator orientation="vertical" /><Note>Docs</Note><Ui.Separator orientation="vertical" /><Note>Source</Note></div>,
  skeleton: () => <Column gap={12}><Ui.Skeleton /><div style={{ width: "80%" }}><Ui.Skeleton /></div><div style={{ width: "55%" }}><Ui.Skeleton /></div></Column>,
  progress: () => <Column gap={20}>{[12, 48, 100].map(n => <Column key={n}><Ui.Label>{n === 100 ? "Uploaded" : `Uploading, ${n}%`}</Ui.Label><Ui.Progress value={n} /></Column>)}</Column>,
  card: p => <Ui.Card><Ui.CardHeader className={on(p, "border") ? "border-b" : ""}><Ui.CardTitle>Team plan</Ui.CardTitle><Ui.CardDescription>Billed monthly.</Ui.CardDescription>{on(p, "action") && <Ui.CardAction><Ui.Button variant="outline" size="sm">Change</Ui.Button></Ui.CardAction>}</Ui.CardHeader><Ui.CardContent><Column gap={16}><Field name="Workspace name"><Ui.Input defaultValue="Harbour Street" /></Field><Field name="Invoice email"><Ui.Input placeholder="accounts@example.com" /></Field></Column></Ui.CardContent><Ui.CardFooter className={on(p, "border") ? "border-t" : ""}><Ui.Button>Save changes</Ui.Button></Ui.CardFooter></Ui.Card>,
  alert: p => <Ui.Alert variant={p.variant as never}>{on(p, "icon") && <CircleAlert />}<Ui.AlertTitle>Your payment did not go through</Ui.AlertTitle><Ui.AlertDescription>Your bank declined the card.<p>Check its number, or pay another way.</p></Ui.AlertDescription></Ui.Alert>,
  input: (p, has) => <Field name={p.type === "file" ? "Picture" : "Email"} wrong={has("invalid") ? (p.type === "file" ? "Choose a picture first." : "Enter an email address.") : undefined}><Ui.Input {...subject} type={p.type} placeholder="name@example.com" disabled={has("disabled")} {...aria(has)} /></Field>,
  textarea: (_, has) => <Field name="Message" wrong={has("invalid") ? "Write a message first." : undefined}><Ui.Textarea {...subject} placeholder="Type your message here." disabled={has("disabled")} {...aria(has)} /></Field>,
  checkbox: (_, has) => <Choice name="Email me about new releases"><Ui.Checkbox {...subject} checked={has("selected")} disabled={has("disabled")} {...aria(has)} /></Choice>,
  switch: (p, has) => <Choice name="Airplane mode"><Ui.Switch {...subject} size={p.size as never} checked={has("selected")} disabled={has("disabled")} {...aria(has)} /></Choice>,
  "radio-group": (_, has) => <Ui.RadioGroup value={has("selected") ? "cosy" : "compact"}><Choice name="Cosy"><Ui.RadioGroupItem {...subject} value="cosy" disabled={has("disabled")} {...aria(has)} /></Choice><Choice name="Comfortable"><Ui.RadioGroupItem value="comfortable" /></Choice><Choice name="Compact"><Ui.RadioGroupItem value="compact" /></Choice></Ui.RadioGroup>,
  "select-trigger": (p, has) => <Ui.Select open={has("open")} value={on(p, "placeholder") ? "" : "apple"} disabled={has("disabled")}><Ui.SelectTrigger size={p.size as never} {...aria(has)}><Ui.SelectValue placeholder="Pick a fruit">{on(p, "placeholder") ? undefined : "Apple"}</Ui.SelectValue></Ui.SelectTrigger>{has("open") && fruit("popper", {})}</Ui.Select>,
  // Laid over its trigger, the list needs room above for what comes before the chosen row.
  "select-item": (p, has) => <div style={p.position === "popper" ? {} : { paddingTop: 88 }}><Ui.Select open value={has("selected") ? "banana" : "apple"}><Ui.SelectTrigger><Ui.SelectValue>{has("selected") ? "Banana" : "Apple"}</Ui.SelectValue></Ui.SelectTrigger>{fruit(p.position, { ...subject, disabled: has("disabled") })}</Ui.Select></div>,
  tabs: (p, has) => <Ui.Tabs orientation={p.orientation as never} value={has("selected") ? "account" : "password"}><Ui.TabsList variant={p.variant as never}>{sections.map(([key, name, Icon], i) => <Ui.TabsTrigger key={key} value={key} disabled={i === 0 && has("disabled")}><Icon />{name}</Ui.TabsTrigger>)}</Ui.TabsList>{sections.map(([key, , , words]) => <Ui.TabsContent key={key} value={key}><Note>{words}</Note></Ui.TabsContent>)}</Ui.Tabs>,
  accordion: (_, has) => <Ui.Accordion type="single" collapsible value={has("open") ? questions[0][0] : ""}>{questions.map(([asked, answer], i) => <Ui.AccordionItem key={asked} value={asked}><Ui.AccordionTrigger disabled={i === 0 && has("disabled")}>{asked}</Ui.AccordionTrigger><Ui.AccordionContent>{answer}</Ui.AccordionContent></Ui.AccordionItem>)}</Ui.Accordion>,
  dialog: () => <Ui.Dialog open><Ui.DialogContent><Ui.DialogHeader><Ui.DialogTitle>Edit profile</Ui.DialogTitle><Ui.DialogDescription>Change your details, then save them.</Ui.DialogDescription></Ui.DialogHeader><Column gap={16}><Field name="Name"><Ui.Input defaultValue="Ada Lovelace" /></Field><Field name="Username"><Ui.Input defaultValue="@ada" /></Field></Column><Ui.DialogFooter><Ui.Button variant="outline">Cancel</Ui.Button><Ui.Button>Save changes</Ui.Button></Ui.DialogFooter></Ui.DialogContent></Ui.Dialog>,
  "alert-dialog": p => <Ui.AlertDialog open><Ui.AlertDialogContent size={p.size as never}><Ui.AlertDialogHeader>{on(p, "media") && <Ui.AlertDialogMedia><Trash2 /></Ui.AlertDialogMedia>}<Ui.AlertDialogTitle>Delete this project?</Ui.AlertDialogTitle><Ui.AlertDialogDescription>This deletes the project and its files for everyone. You cannot undo it.</Ui.AlertDialogDescription></Ui.AlertDialogHeader><Ui.AlertDialogFooter><Ui.AlertDialogCancel>Cancel</Ui.AlertDialogCancel><Ui.AlertDialogAction>Delete</Ui.AlertDialogAction></Ui.AlertDialogFooter></Ui.AlertDialogContent></Ui.AlertDialog>,
  "dropdown-menu": menu("DropdownMenu", Ui.DropdownMenu),
  "context-menu": menu("ContextMenu", Ui.ContextMenu),
  popover: () => <Ui.Popover open><Ui.PopoverTrigger asChild><Ui.Button variant="outline">Open popover</Ui.Button></Ui.PopoverTrigger><Ui.PopoverContent align="start"><Column gap={16}><Ui.PopoverHeader><Ui.PopoverTitle>Dimensions</Ui.PopoverTitle><Ui.PopoverDescription>Set the size of the layer.</Ui.PopoverDescription></Ui.PopoverHeader><Field name="Width"><Ui.Input defaultValue="100%" /></Field><Field name="Height"><Ui.Input defaultValue="25px" /></Field></Column></Ui.PopoverContent></Ui.Popover>,
  tooltip: () => <div style={{ paddingTop: 48, paddingLeft: 24 }}><Ui.TooltipProvider><Ui.Tooltip open><Ui.TooltipTrigger asChild><Ui.Button variant="outline">Save</Ui.Button></Ui.TooltipTrigger><Ui.TooltipContent>Save this page</Ui.TooltipContent></Ui.Tooltip></Ui.TooltipProvider></div>,
  table: (p, has) => {
    const box = (name: string, ticked: boolean) => <Ui.Checkbox aria-label={name} checked={ticked} />
    return <Ui.Table><Ui.TableCaption>Your recent invoices</Ui.TableCaption><Ui.TableHeader><Ui.TableRow>{on(p, "checkbox") && <Ui.TableHead>{box("Select every invoice", false)}</Ui.TableHead>}{["Invoice", "Status", "Method", "Amount"].map(name => <Ui.TableHead key={name}>{name}</Ui.TableHead>)}</Ui.TableRow></Ui.TableHeader>
      <Ui.TableBody>{invoices.map((row, i) => <Ui.TableRow key={row[0]} {...(i === 1 ? subject : {})} data-state={i === 1 && has("selected") ? "selected" : undefined}>{on(p, "checkbox") && <Ui.TableCell>{box(`Select ${row[0]}`, i === 1 && has("selected"))}</Ui.TableCell>}{row.map((cell, at) => <Ui.TableCell key={cell}>{cell}{i === 1 && at === 0 && has("open") && <i aria-expanded="true" />}</Ui.TableCell>)}</Ui.TableRow>)}</Ui.TableBody>
      <Ui.TableFooter><Ui.TableRow>{on(p, "checkbox") && <Ui.TableCell />}<Ui.TableCell>Total</Ui.TableCell><Ui.TableCell /><Ui.TableCell /><Ui.TableCell>$750.00</Ui.TableCell></Ui.TableRow></Ui.TableFooter></Ui.Table>
  },
}

// A picture for a scene, by its part where a component has several, else by the component.
export const pictured = (component: string, primary: string): Draw | undefined => pictures[primary] ?? pictures[component]
// The points an app gives each component to fill.
export const room: Record<string, number> = { table: 560, "context-menu": 420, tabs: 420 }
