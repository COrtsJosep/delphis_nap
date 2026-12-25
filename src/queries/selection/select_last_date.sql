select 
	max(
		coalesce(current_date, (select max(date) from expenses)),
		coalesce(current_date, (select max(date) from incomes)),
		coalesce(current_date, (select max(date) from fund_movements)),
		coalesce(current_date, (select max(creation_date) from accounts))
	) as 'last_date!'
