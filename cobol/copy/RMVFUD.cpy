      *> Data of the uncertain entries (see RMVFUP). Put it in WORKING-STORAGE after RMVFDET.
      *> Set RM-U-VALUE(i) and RM-U-STD(i) for each input, then PERFORM the entry NAME-U.
       78 RM-NOTE-NEAR-LIMIT   VALUE 1.
       78 RM-NOTE-UNAVAILABLE  VALUE 2.
       01 RM-U-VALUE        COMP-2 OCCURS 16.
       01 RM-U-STD          COMP-2 OCCURS 16.
       01 RM-U-GRAD         COMP-2 OCCURS 16.
       01 RM-U-CORR-PTR     USAGE POINTER VALUE NULL.
       01 RM-U-SHIELDS      PIC 9(9) COMP-5 VALUE 1.
       01 RM-U-OUT-VALUE    COMP-2.
       01 RM-U-OUT-STD      COMP-2.
       01 RM-U-OUT-NOTE     PIC S9(9) COMP-5 VALUE 0.
       01 RM-U-STATUS       PIC S9(9) COMP-5.
       01 RM-U-NOTE-PTR     USAGE POINTER.
       01 RM-U-NOTE-TEXT    PIC X(128).
