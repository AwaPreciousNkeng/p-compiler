use std::mem::size_of;

const VECTOR_ELEMENT_INCREMENT: usize = 20;

bitflags::bitflags! {
    struct VectorFlag: u32 {
        const PEEK_DECREMENT = 0b00000001;
    }
}

pub struct Vector<T> {
    data: Vec<T>,
    pindex: usize,
    mindex: usize,
    flags: VectorFlag,
    saves: Option<Box<Vector<T>>>
}

impl <T> Vector<T> {
    fn vector_in_bounds_for_at(&self, index: usize) -> bool {
        index < self.data.len()
    }

    fn vector_in_bounds_for_pop(&self, index: usize) -> bool {
        index < self.mindex
    }

    fn vector_assert_bounds_for_pop(&self, index: usize) {
        assert!(self.vector_in_bounds_for_pop(index));
    }

    pub fn vector_create() -> Self {
        Vector {
            data: Vec::with_capacity(VECTOR_ELEMENT_INCREMENT),
            pindex: 0,
            mindex: VECTOR_ELEMENT_INCREMENT,
            flags: VectorFlag::empty(),
            saves: None,
        }
    }

    pub fn vector_element_size(&self) -> usize {
        size_of::<T>()
    }

    pub fn vector_push(&mut self, element: T) {
        if self.data.len() >= self.mindex {
            self.mindex += VECTOR_ELEMENT_INCREMENT;
            self.data.reserve(VECTOR_ELEMENT_INCREMENT);
        }

        self.data.push(element);
    }

    pub fn vector_at(&self, index: usize) -> Option<&T> {
        self.data.get(index)
    }

    pub fn vector_pop(&mut self) -> Option<T> {
        self.data.pop()
    }

    pub fn vector_back(&self) -> Option<&T> {
        self.data.last()
    }

    pub fn vector_clear(&mut self) {
        self.data.clear();
        self.pindex = 0;
    }
}
