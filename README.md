```
██████╗ ██╗   ██╗███╗   ███╗██████╗
██╔══██╗██║   ██║████╗ ████║██╔══██╗
██████╔╝██║   ██║██╔████╔██║██████╔╝
██╔══██╗██║   ██║██║╚██╔╝██║██╔═══╝
██║  ██║╚██████╔╝██║ ╚═╝ ██║██║
╚═╝  ╚═╝ ╚═════╝ ╚═╝     ╚═╝╚═╝
```
`RUMP` is a boolean expression database. In essence, it is a queriable map from boolean expressions to documents. It is designed with rule(s) engines, stream filtering and decision systems in mind.
```
targeting> INSERT city=NYC and age>=3 VALUE {docid=3}
targeting> INSERT city IN {'NYC', 'ATL'} AND (age>20 AND age<30) VALUE {docid=8}

targeting>> MATCH {city=NYC age=25};
<<[
    {docid=3}
    {docid=8}
]

targeting>> MATCH {city=NYC age=25} | {&docid, $age};
<<[
    {docid=8, age=25}
    {docid=8, age=25}
]
```
Expressions in `rump` are organized into **spaces**. By default, spaces have an *adaptive* schema; as you add expressions, the schema is constrained.  
```
targeting> DESCRIBE;
<<{
    fields={
        city=(string)
        age=(integer)
    }
}
```

```python
Targeting.value(docid=3).insert(city="NYC", age__gte=3)
```