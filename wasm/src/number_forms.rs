// Exact-number transport for the generated wasm forms.
use super::{Reader, Fault, RefCell, MAX_VALUES, address, STATE, State, zero_detail,
    PhantomData, RM_PARAXIAL_WASM_BAD_CALL};

struct RatioReader<'a> {
    reader: Reader<'a, f64>,
    ratios: &'a [i64],
}

impl RatioReader<'_> {
    fn check(&self, count: usize) -> Result<(), Fault> {
        if self.reader.values.len() != count || self.ratios.len() != count * 2 {
            return Err(Fault::BadCall("wrong ratio argument count"));
        }
        Ok(())
    }

    fn ratio(&mut self, index: usize) -> Result<(i64, i64), Fault> {
        self.reader.next += 1;
        self.ratios.get(index * 2)
            .copied()
            .zip(self.ratios.get(index * 2 + 1).copied())
            .ok_or(Fault::BadCall("missing ratio argument"))
    }
}

std::thread_local! {
    static RATIOS: RefCell<Vec<i64>> = const { RefCell::new(Vec::new()) };
}

/// Allocate the signed 64-bit ratio input slots. Returns zero for an excessive count.
#[unsafe(no_mangle)]
pub(super) extern "C" fn rm_paraxial_wasm_ratios(count: u32) -> u32 {
    let Some(count) = usize::try_from(count).ok().filter(|c| *c <= MAX_VALUES) else { return 0; };
    RATIOS.with(|cell| {
        let mut values = cell.borrow_mut();
        values.clear();
        values.resize(count, 0);
        address(values.as_ptr())
    })
}

/// Call a ratio form. Exact output is UTF-8 numerator and denominator in the note buffer.
#[unsafe(no_mangle)]
pub(super) extern "C" fn rm_paraxial_wasm_call_ratio(function: u32) -> i32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let State { args, result, notes, detail, .. } = &mut *state;
        result.clear();
        notes.clear();
        *detail = zero_detail();
        let outcome = RATIOS.with(|cell| {
            let ratios = cell.borrow();
            let mut reader = RatioReader { reader: Reader { values: args, next: 0, bad: false, kind: PhantomData }, ratios: &ratios };
            generated::dispatch(function, &mut reader, result, notes)
        });
        match outcome {
            Ok(()) => {}
            Err(Fault::BadCall(_)) => detail.code = RM_PARAXIAL_WASM_BAD_CALL,
            Err(Fault::Core(fault)) => *detail = fault.detail(),
        }
        detail.code
    })
}

mod generated { include!("number_forms_generated.rs"); }
