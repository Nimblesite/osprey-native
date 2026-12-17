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

# One date in a month's grid, including dates in adjacent months.
type CalendarCell {
    date: CalendarDate
    outside: Bool
}
