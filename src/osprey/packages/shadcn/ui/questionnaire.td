typeDiagram

# osprey namespace shadcn_ui

type QuestionnaireCondition {
    question: Int
    choice: Int
}

# The choices and validation rules for one question, in authored order.
type QuestionnaireQuestion {
    key: Int
    required: Bool
    multiple: Bool
    freeText: Bool
    choices: List<Int>
    condition: Option<QuestionnaireCondition>
}

union QuestionnaireResponse {
    QuestionnaireSelected { choices: List<Int> }
    QuestionnaireWritten { text: String }
    QuestionnaireSkipped
}

type QuestionnaireAnswer {
    question: Int
    response: QuestionnaireResponse
}

type QuestionnaireState {
    active: Int
    answers: List<QuestionnaireAnswer>
}

union QuestionnaireAction {
    QuestionnairePick { choice: Int }
    QuestionnaireEnter { text: String }
    QuestionnaireNextStep
    QuestionnairePreviousStep
    QuestionnaireSkipStep
    QuestionnaireSubmitStep
    QuestionnaireReset
}

# Reject a combination of answers and return to the question the person can correct.
type QuestionnaireRule {
    whenever: List<QuestionnaireCondition>
    revise: Int
    message: String
}

# The current screen of an authored questionnaire and the result of its last action.
type QuestionnaireSession {
    questions: List<QuestionnaireQuestion>
    current: QuestionnaireState
    initial: QuestionnaireState
    rules: List<QuestionnaireRule>
    issue: Option<String>
    submission: Option<List<QuestionnaireAnswer>>
}

type QuestionnaireSummaryChoice {
    choice: Int
    text: String
}

type QuestionnaireSummaryField {
    question: Int
    label: String
    choices: List<QuestionnaireSummaryChoice>
    absent: String
    skipped: String
}

union QuestionnaireProjection {
    QuestionPanel { question: Int }
    QuestionChoice { question: Int, choice: Int }
    QuestionActionState { action: QuestionnaireAction }
    QuestionCloseDialog
    QuestionIssue
    QuestionSubmission
    QuestionSummary { fields: List<QuestionnaireSummaryField> }
    QuestionProgress
    QuestionProgressCompact
    QuestionFlagIssue
}
