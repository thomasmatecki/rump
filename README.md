```
██████╗ ██╗   ██╗███╗   ███╗██████╗
██╔══██╗██║   ██║████╗ ████║██╔══██╗
██████╔╝██║   ██║██╔████╔██║██████╔╝
██╔══██╗██║   ██║██║╚██╔╝██║██╔═══╝
██║  ██║╚██████╔╝██║ ╚═╝ ██║██║
╚═╝  ╚═╝ ╚═════╝ ╚═╝     ╚═╝╚═╝
```
`RUMP` is a boolean expression index. In essence, it is a queriable map from boolean expressions to documents. Talk to it like any other backing datastore, the same as you would a key-value store a relational database. It tries to be fast.

It is designed with rule engines, stream filtering and decision systems in mind. 

Most simply:
```
# Insert mappings from boolean expressions to `documents` into our index.
default> INSERT city='NYC' AND age>=3 MATCHING {id=3}
default> INSERT city IN {'NYC', 'ATL'} AND (age>20 AND age<30) MATCHING {id=8}

# Get all documents associated with boolean expression that match assignment `{city='NYC' age=25}`.
default>> MATCH {city='NYC' age=25};
<<[
    {id=3}
    {id=8}
]
```

So,
 * A _boolean expression_ is associated with a _document_ in the index.
 * The input to the `MATCH` command is called an _assignment_.
 * The output is a set of documents.

That's the gist.

Expressions in `rump` are organized into **spaces**. By default, spaces have an *adaptive* schema; as you add expressions, the schema is constrained.  

`DESCRIBE` prints the schema of the current space:
```
targeting> DESCRIBE;
<<{
    fields={
        age=(integer)
        city=(string)
    }
}
```
