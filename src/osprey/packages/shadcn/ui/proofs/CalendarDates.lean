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

end Shadcn.CalendarDates
