/*
  ██████╗ ██╗   ██╗███╗   ███╗██████╗
  ██╔══██╗██║   ██║████╗ ████║██╔══██╗
  ██████╔╝██║   ██║██╔████╔██║██████╔╝
  ██╔══██╗██║   ██║██║╚██╔╝██║██╔═══╝
  ██║  ██║╚██████╔╝██║ ╚═╝ ██║██║
  ╚═╝  ╚═╝ ╚═════╝ ╚═╝     ╚═╝╚═╝
*/

mod boolean_expr;
mod conjunct;
mod match_list;

fn main() {
    let mut inverted_index = conjunct::ConjunctionIndex::new();
    let s = "age = 3 AND state = CA AND gender='M'";
    unimplemented!()
}
