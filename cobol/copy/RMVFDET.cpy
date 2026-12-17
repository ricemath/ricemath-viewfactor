      *> struct rm_viewfactor_error_detail (208 bytes). Pass BY REFERENCE.
       01 RM-DETAIL.
          05 RM-DETAIL-CODE            PIC S9(9) COMP-5.
          05 RM-DETAIL-SET             PIC 9(9) COMP-5.
          05 RM-DETAIL-EXPECTED        PIC 9(18) COMP-5.
          05 RM-DETAIL-FOUND           PIC 9(18) COMP-5.
          05 RM-DETAIL-INDEX           PIC 9(18) COMP-5.
          05 RM-DETAIL-EXPECTED-VALUE  COMP-2.
          05 RM-DETAIL-FOUND-VALUE     COMP-2.
          05 RM-DETAIL-FIELD           PIC X(32).
          05 RM-DETAIL-REASON          PIC X(128).
