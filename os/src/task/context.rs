// 24301006 黄飞鹏 2026-12-03
#[repr(C)]
pub struct TaskContext {
    ra: usize,
    s: [usize; 12],
}

impl TaskContext {
    pub fn goto_restore() -> Self {
        extern "C" { fn __restore(); }
        Self {
            ra: __restore as *const () as usize,
            s: [0; 12],
        }
    }
}
