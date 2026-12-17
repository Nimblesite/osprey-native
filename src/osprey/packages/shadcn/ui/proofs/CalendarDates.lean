import Init.Omega

-- Integer models of the bounded calculations in calendar_dates.ospml.
namespace Shadcn.CalendarDates

def yearStart (year : Int) : Int :=
  let before := year - 1
  365 * before + before / 4 - before / 100 + before / 400

def monthStart (leap : Bool) (month : Int) : Int :=
  let days := (367 * month - 362) / 12
  if month ≤ 2 then days else days - (if leap then 1 else 2)

theorem year_start_increases (year : Int) : yearStart year < yearStart (year + 1) := by
  dsimp [yearStart]
  omega

theorem month_start_is_ordered (month : Int) (leap : Bool)
    (atLeastJanuary : 1 ≤ month) (beforeDecember : month < 12) :
    28 ≤ monthStart leap (month + 1) - monthStart leap month ∧
    monthStart leap (month + 1) - monthStart leap month ≤ 31 := by
  cases leap <;> simp [monthStart] <;> split <;> split <;> omega

theorem grid_contains_month (before days : Nat) (leading : before ≤ 6)
    (shortest : 28 ≤ days) (longest : days ≤ 31) :
    before + days ≤ 7 * ((before + days + 6) / 7) ∧
    28 ≤ 7 * ((before + days + 6) / 7) ∧
    7 * ((before + days + 6) / 7) ≤ 42 := by
  omega

def weekIndex (day first : Int) : Int := (day - first) / 7 + 1

theorem week_index_range (day first next weeks : Int)
    (startsAligned : next - first = 7 * weeks) (longestYear : next - first ≤ 372)
    (inYear : first ≤ day ∧ day < next) :
    1 ≤ weekIndex day first ∧ weekIndex day first ≤ 53 := by
  unfold weekIndex
  omega

theorem days_in_row_share_week (first row offset : Int) (inRow : 0 ≤ offset ∧ offset < 7) :
    weekIndex (first + 7 * row + offset) first = row + 1 := by
  unfold weekIndex
  omega

end Shadcn.CalendarDates
