--  Copyright (c) 2026 Kevin J. Rice

package Doc_Example is
   --  The text that the example program prints. docs/ada.md holds the same
   --  code and the same text.
   function Output return String;
   function Image (Value : Long_Float) return String;
end Doc_Example;
