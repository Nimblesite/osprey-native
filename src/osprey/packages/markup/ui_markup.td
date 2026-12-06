typeDiagram

type ScreenPackHeader {
    schemaMajor: Int
    schemaMinor: Int
    fingerprint: String
    screenName: String
}

union Tone { Primary {} Secondary {} Accent {} Good {} Caution {} Danger {} }

union TextRole { Display {} Large {} Title {} Heading {} Lead {} Headline {} Body {} Callout {} Caption {} Eyebrow {} Mono {} }

union ButtonRole { Prominent {} Plain {} Destructive {} Filled {} }

union Axis { Vertical {} Horizontal {} }

union Side { Leading {} Trailing {} }

union Commit { OnEdit {} OnSubmit {} }

union InputKind { IsBool {} IsNumber {} IsText {} IsTrigger {} IsList {} }

union Comparison { Equal {} Unequal {} Below {} Above {} }

union Figure { DiscFigure {} TextFigure {} SpriteFigure {} RoundedFigure {} TriangleFigure {} RectFigure {} PolylineFigure {} CableFigure {} }

union AccessRole { Pressable {} Slidable {} Popup {} MenuItem {} Unannounced {} }

union Sort {
    Stacked {} Gridded {} Worded {} Labelled {} Badged {} Pressed {} Picked {} Toggled {}
    Fielded {} Metered {} Progressing {} Pictured {} Blank {} Framing {} Drawn {} Spaced {} Divided {}
    Screened {} SplitView {} AsideView {} Tabbed {} Disclosed {} Dialoged {} Alerted {} Rowed {}
}

type Choice {
    choiceKey: String
    choiceLabel: String
}

type Token {
    tokenName: String
    tokenLight: String
    tokenDark: String
}

type Theme {
    tokens: List<Token>
    spacing: List<Int>
    feedback: Int
    settle: Int
}

type FlagBox { valueFlag: Bool }
type AmountBox { valueAmount: Float }
type WordsBox { valueWords: String }
type ChoicesBox { valueChoices: List<Choice> }

union Value {
    Unset {}
    Flag(FlagBox)
    Amount(AmountBox)
    Words(WordsBox)
    Choices(ChoicesBox)
}

type CondChildrenBox { childIndices: List<Int> }
type CondNotBox { negatedIndex: Int }
type FiredBox { firedName: String }
type InStateBox { inLayer: String inStates: List<String> }
type ComparedBox { comparedInput: String comparedBy: Comparison comparedWith: Value }

union ConditionNode {
    Always {}
    AllOf(CondChildrenBox)
    AnyOf(CondChildrenBox)
    Negated(CondNotBox)
    Fired(FiredBox)
    InState(InStateBox)
    Compared(ComparedBox)
}

type Entry {
    entryRequest: String
    entryWith: List<String>
}

type Transition {
    moveFrom: String
    moveTo: String
    moveWhen: Int
    moveEase: String
}

type BlendPose {
    poseAt: Float
    poseProperty: String
    poseValue: Float
}

type BlendSpec {
    blendName: String
    blendInput: String
    blendPoses: List<BlendPose>
}

type StateSpec {
    phaseName: String
    phaseEnter: List<Entry>
    phaseExit: List<Entry>
}

type MachineLayer {
    layerName: String
    layerInitial: String
    layerPhases: List<StateSpec>
    layerMoves: List<Transition>
    layerBlends: List<BlendSpec>
}

type FixedBox { fixedAt: Float }
type TemplatedBox { filledFrom: String }

union Measure {
    Fixed(FixedBox)
    Templated(TemplatedBox)
}

type EachBox { eachIn: String eachKey: String eachDx: Float eachDy: Float }

union Repeat {
    Once {}
    Each(EachBox)
}

type StampGeom {
    markX: Measure
    markY: Measure
    markW: Measure
    markH: Measure
    markRadius: Measure
    markAngle: Measure
}

type StampMetrics {
    markSize: Measure
    markAnchor: Measure
    markWeight: Measure
    markIndex: Measure
    markTurn: Measure
    markDepth: Measure
}

type StampPaint {
    markAlpha: Measure
    markStroke: Measure
    markDash: Measure
    markStroked: Bool
    markColour: String
    markText: String
}

type Stamp {
    stampId: String
    markFigure: Figure
    markGeom: StampGeom
    markMetrics: StampMetrics
    markPaint: StampPaint
    markPoints: List<Measure>
    markWhen: Int
    markEach: Repeat
}

type FireBox { fireName: String }
type AssignBox { assignName: String assignFire: String }
type PutBox { putName: String putValue: Value putFire: String }

union Lever {
    NoLever {}
    Fire(FireBox)
    Assign(AssignBox)
    Put(PutBox)
}

type SliderBox {
    slideMin: Measure
    slideMax: Measure
    slideSet: String
    slideFire: String
    slideOf: String
}

union Slide {
    Unslid {}
    Slider(SliderBox)
}

type DraggerBox { dragX: String dragY: String }

union Drag {
    Undragged {}
    Dragger(DraggerBox)
}

type AreaBounds {
    areaX: Measure
    areaY: Measure
    areaW: Measure
    areaH: Measure
}

type Area {
    areaId: String
    areaBounds: AreaBounds
    areaRole: AccessRole
    areaLabel: String
    areaLever: Lever
    areaSlide: Slide
    areaDrag: Drag
    areaWhen: Int
    areaEach: Repeat
}

type BoardBox {
    boardWidth: Measure
    boardHeight: Measure
    boardZoom: Measure
    boardAtlas: List<String>
    boardMarks: List<Stamp>
    boardAreas: List<Area>
}

union Artwork {
    Unboarded {}
    Boarded(BoardBox)
}

type Skin {
    skinName: String
    skinTheme: Theme
    skinBoard: Artwork
}

type TemplateLayout {
    tplAxis: Axis
    tplSide: Side
    tplWidth: Measure
    tplHeight: Measure
    tplGap: Measure
    tplPadding: Measure
    tplRadius: Measure
}

type TemplateAlign {
    tplAlign: String
    tplCross: String
    tplGrow: Bool
    tplColumns: List<String>
    tplFill: String
    tplInk: String
    tplLine: String
    tplShadow: String
}

type TemplateText {
    tplText: String
    tplSymbol: String
    tplDetail: String
    tplTextRole: TextRole
    tplButtonRole: ButtonRole
    tplTone: Tone
}

type TemplateBinding {
    tplEnabled: Int
    tplCommit: Commit
    tplLever: Lever
    tplChoices: String
    tplSelected: String
    tplValue: String
    tplAmount: Measure
    tplTotal: Measure
    tplSource: String
    tplAlt: String
}

type TemplateNode {
    tplId: String
    tplSort: Sort
    tplWhen: Int
    tplChildren: List<Int>
    tplLayout: TemplateLayout
    tplAlign: TemplateAlign
    tplText: TemplateText
    tplBinding: TemplateBinding
    tplMarks: List<Stamp>
    tplEach: Repeat
}

type KnobSpec {
    knobName: String
    knobType: InputKind
    knobDefault: Value
}

type CommandSpec {
    cmdName: String
    cmdParamNames: List<String>
    cmdParamTypes: List<String>
}

type ScreenPack {
    header: ScreenPackHeader
    knobs: List<KnobSpec>
    commands: List<CommandSpec>
    conditions: List<ConditionNode>
    layers: List<MachineLayer>
    templates: List<TemplateNode>
    rootTemplateIndex: Int
    skins: List<Skin>
}
