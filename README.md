```
██████╗ ██╗   ██╗███╗   ███╗██████╗
██╔══██╗██║   ██║████╗ ████║██╔══██╗
██████╔╝██║   ██║██╔████╔██║██████╔╝
██╔══██╗██║   ██║██║╚██╔╝██║██╔═══╝
██║  ██║╚██████╔╝██║ ╚═╝ ██║██║
╚═╝  ╚═╝ ╚═════╝ ╚═╝     ╚═╝╚═╝
```
`RUMP` is a boolean expression database. In essence, it is a queriable map from boolean expressions to documents. 

It is designed with rule engines, stream filtering and decision systems in mind.

Most simply:
```
# Insert mappings from boolean expressions to `documents` into our index.
default> INSERT city='NYC' and age>=3 MATCHING {id=3}
default> INSERT city IN {'NYC', 'ATL'} AND (age>20 AND age<30) MATCHING {id=8}

# Get all documents associated with boolean expression that match assignment `{city='NYC' age=25}`.
default>> MATCH {city='NYC' age=25};
<<[
    {id=3}
    {id=8}
]
# You can "pipe" these documents if you want your answer in a specific shape. 
default>> MATCH {city='NYC' age=25} | {&id, $age};
<<[
    {id=3, age=25}
    {id=8, age=25}
]
# ...perhaps more interestingly, you can pipe this answer to another MATCH statement.
default>> MATCH {city='NYC' age=25} | {&id, $age} | MATCH {$};
```

So,
 * A _boolean expression_ is associated with a _document_ in the index.
 * The input to the `MATCH` command is called an _assignment_.
 * The output is set of documents, and that can be piped back. Think of this as converting a document back into an assignment.

That's the gist.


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
Targeting.value(id=3).insert(city="NYC", age__gte=3)
```