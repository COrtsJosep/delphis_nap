select 
	max(
		coalesce((select max(date) from expenses), current_date),
		coalesce((select max(date) from incomes), current_date),
		coalesce((select max(date) from fund_movements), current_date),
		coalesce((select max(creation_date) from accounts), current_date)
	) as 'last_date!'
