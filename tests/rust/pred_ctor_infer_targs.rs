// The type arguments of a generic predicate constructor are inferred from its
// arguments in open and close statements.
/*@

pred_ctor holds<T>(p: *T)() = *p |-> ?v;

pred_ctor holds_any<T>(n: i32)() = true;

lem roundtrip(p: *u16)
    req *p |-> ?v;
    ens *p |-> _;
{
    close holds(p)();
    open holds(p)();
}

// A lifetime parameter is inferred from a reference argument.
pred_ctor borrowed<'a>(r: &'a u8)() = true;

lem lifetime_roundtrip<'b>(r: &'b u8)
    req true;
    ens true;
{
    close borrowed(r)();
    open borrowed(r)();
}

lem not_inferable()
    req true;
    ens true;
{
    close holds_any(0)(); //~should_fail
    leak holds_any::<u8>(0)();
}

@*/

fn main() {}
