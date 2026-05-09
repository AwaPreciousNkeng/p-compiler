use std::fmt::Arguments;

const BUFFER_REALLOC_AMOUNT: usize = 2000;

struct Buffer {
    data: String,
    cursor: usize,
}

impl Buffer {
    pub fn new() -> Self {
        Self {
            data: String::with_capacity(BUFFER_REALLOC_AMOUNT),
            cursor: 0,
        }
    }

    /// Read the current character and move the cursor forward
    pub fn read(&mut self) -> Option<char> {
      let ch = self.data.chars().nth(self.cursor);
      if ch.is_some() {
          self.cursor += 1;
      }
      ch
    }

    /// Peek current character without the cursor
    pub fn peek(&self) -> Option<char> {
        self.data.chars().nth(self.cursor)
    }


    /// Write one character into the buffer
    pub fn write(&mut self, ch: char) {
        self.data.push(ch);
    }

    /// Append a string
    pub fn push_str(&mut self, s: &str) {
        self.data.push_str(s);
    }

    /// printf-style formatting
    pub fn printf(&mut self, args: Arguments) {
        self.data.push_str(&args.to_string());
    }

    /// Get buffer contents
    pub fn as_str(&self) -> &str {
        &self.data
    }

    /// Total length of data
    pub fn len(&self) -> usize {
        self.data.len()
    }

    // Check if empty
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Reset read cursor
    pub fn reset_cursor(&mut self) {
        self.cursor = 0;
    }

    /// Clear entire buffer
    pub fn clear(&mut self) {
        self.data.clear();
        self.cursor = 0;
    }

}