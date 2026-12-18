typeDiagram

# osprey namespace shadcn_ui

# A civil date in the proleptic Gregorian calendar [SHADCN-CALENDAR-DATES].
type CalendarDate {
    year: Int
    month: Int
    day: Int
}

union CalendarWeekday {
    CalendarSunday
    CalendarMonday
    CalendarTuesday
    CalendarWednesday
    CalendarThursday
    CalendarFriday
    CalendarSaturday
}

type CalendarWeekdayText {
    short: String
    long: String
}

# One date in a month's grid, including dates in adjacent months.
type CalendarCell {
    date: CalendarDate
    outside: Bool
}

union CalendarCommit { KeepDatePickerOpen CloseDatePicker }

union CalendarLanguage { CalendarEnglish CalendarArabic }

union CalendarDateFormat { OrdinalDate NumericDate ArabicDate }

union CalendarSelection { SingleDay MultipleDays DayRange }

# The first endpoint and, once the range is complete, the second endpoint.
type CalendarInterval {
    start: CalendarDate
    end: Option<CalendarDate>
}

# The length of the month names in a caption dropdown.
union CalendarMonthNames { ShortMonthNames FullMonthNames }

# Text below a day number, with separate weekday and weekend labels.
type CalendarNotes {
    weekday: String
    weekend: String
}

# The inclusive year bounds for a calendar caption with month and year selectors.
type CalendarYears {
    firstYear: Int
    lastYear: Int
    names: CalendarMonthNames
}

# A displayed Gregorian month and which of its dates can be selected.
type CalendarMonth {
    year: Int
    month: Int
    months: Int
    first: CalendarWeekday
    today: Option<CalendarDate>
    selected: List<CalendarDate>
    unavailable: List<CalendarDate>
    booked: List<CalendarDate>
    fixedWeeks: Bool
    weekNumbers: Bool
    selection: CalendarSelection
    caption: Option<CalendarYears>
    commit: CalendarCommit
    notes: Option<CalendarNotes>
    language: CalendarLanguage
}
