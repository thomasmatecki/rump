# `rump` 

`rump` is a boolean expression database.

```
targeting> INSERT city=NYC and age>=3 VALUE {docid=3}
targeting> INSERT city IN {'NYC', 'ATL'} AND (age>30 AND age<30) VALUE {docid=8}

targeting>> MATCH {city=NYC age=25};
<<[
    {docid=8}
    {docid=8}
]

targeting>> MATCH {city=NYC age=25} | {&docid, $age};
<<[
    {docid=8, age=25}
    {docid=8, age=25}
]
```

Expressions in `rump` are organized into a **spaces**. By default, spaces have an *adaptive* schema; as you add expressions, the schema is constrained.  
```
targeting> DESCRIBE;
<<{
    fields={
        city=[string]
        age=[integer]
    }
}
targeting> CONSTRAIN 
```


