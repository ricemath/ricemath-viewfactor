*> Replays the rows of tests/data for perpendicular_rectangles_offset, sphere_to_triangle and
*> gray_enclosure_heat_flows against the C library (binary file made by cobol/gen.py --cases-data).
*> Usage: test-data CASEFILE
IDENTIFICATION DIVISION.
PROGRAM-ID. TEST-DATA.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT CASES ASSIGN TO CASE-PATH
        ORGANIZATION IS SEQUENTIAL
        FILE STATUS IS CASE-FS.
DATA DIVISION.
FILE SECTION.
FD CASES.
01 CASE-REC.
   05 CASE-NAME   PIC X(40).
   05 CASE-KIND   PIC S9(18) COMP-5.
   05 CASE-N      PIC 9(18) COMP-5.
   05 CASE-WLEN   PIC 9(18) COMP-5.
   05 CASE-QLEN   PIC 9(18) COMP-5.
   05 CASE-FLEN   PIC 9(18) COMP-5.
   05 CASE-ALEN   PIC 9(18) COMP-5.
   05 CASE-ELEN   PIC 9(18) COMP-5.
   05 CASE-BLEN   PIC 9(18) COMP-5.
   05 CASE-F      COMP-2 OCCURS 16.
   05 CASE-AREA   COMP-2 OCCURS 4.
   05 CASE-EMIS   COMP-2 OCCURS 4.
   05 CASE-EB     COMP-2 OCCURS 4.
   05 CASE-O      COMP-2 OCCURS 4.
   05 CASE-SCALE  COMP-2.
   05 CASE-K      COMP-2.
WORKING-STORAGE SECTION.
COPY RMVFSTAT.
COPY RMVFDET.
01 CASE-PATH   PIC X(256).
01 CASE-FS     PIC XX.
01 CASE-OUT    COMP-2.
01 CASE-RC     PIC S9(9) COMP-5.
01 SENTINEL    COMP-2 VALUE -777.0.
01 EPS         COMP-2 VALUE 2.220446049250313E-16.
01 TOL         COMP-2.
01 DIFF        COMP-2.
01 WORK-BUF    COMP-2 OCCURS 64.
01 Q-BUF       COMP-2 OCCURS 8.
01 I           PIC 9(9) COMP-5.
01 TOTAL       PIC 9(9) VALUE 0.
01 FAILED      PIC 9(9) VALUE 0.
01 KIND-GOT    PIC S9(9) COMP-5.
PROCEDURE DIVISION.
MAIN.
    ACCEPT CASE-PATH FROM COMMAND-LINE
    OPEN INPUT CASES
    IF CASE-FS NOT = "00"
        DISPLAY "cannot open the case file " CASE-FS
        MOVE 2 TO RETURN-CODE
        STOP RUN
    END-IF
    PERFORM UNTIL CASE-FS NOT = "00"
        READ CASES
            AT END MOVE "10" TO CASE-FS
            NOT AT END PERFORM RUN-CASE
        END-READ
    END-PERFORM
    CLOSE CASES
    DISPLAY TOTAL " cases, " FAILED " failed"
    IF FAILED > 0 OR TOTAL = 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

RUN-CASE.
    ADD 1 TO TOTAL
    MOVE SENTINEL TO CASE-OUT
    COMPUTE TOL = CASE-K * EPS * CASE-SCALE
    EVALUATE CASE-NAME
        WHEN "perpendicular_rectangles_offset"
            CALL "rm_viewfactor_perpendicular_rectangles_offset"
                USING BY REFERENCE CASE-F(1) CASE-F(5)
                BY REFERENCE CASE-OUT RM-DETAIL RETURNING CASE-RC
            PERFORM CHECK-SCALAR
        WHEN "sphere_to_triangle"
            CALL "rm_viewfactor_sphere_to_triangle"
                USING BY REFERENCE CASE-F(1) CASE-F(4) CASE-F(7)
                BY REFERENCE CASE-OUT RM-DETAIL RETURNING CASE-RC
            PERFORM CHECK-SCALAR
        WHEN "gray_enclosure_heat_flows"
            PERFORM VARYING I FROM 1 BY 1 UNTIL I > 8
                MOVE SENTINEL TO Q-BUF(I)
            END-PERFORM
            CALL "rm_viewfactor_gray_enclosure_heat_flows"
                USING BY VALUE CASE-N
                BY REFERENCE CASE-F(1) BY VALUE CASE-FLEN
                BY REFERENCE CASE-AREA(1) BY VALUE CASE-ALEN
                BY REFERENCE CASE-EMIS(1) BY VALUE CASE-ELEN
                BY REFERENCE CASE-EB(1) BY VALUE CASE-BLEN
                BY REFERENCE WORK-BUF(1) BY VALUE CASE-WLEN
                BY REFERENCE Q-BUF(1) BY VALUE CASE-QLEN
                BY REFERENCE RM-DETAIL RETURNING CASE-RC
            PERFORM CHECK-GRAY
        WHEN OTHER
            ADD 1 TO FAILED
            DISPLAY "no call for " CASE-NAME
    END-EVALUATE.

CHECK-SCALAR.
    COMPUTE KIND-GOT = FUNCTION MOD(CASE-RC, 256)
    IF CASE-KIND = 0
        COMPUTE DIFF = FUNCTION ABS(CASE-OUT - CASE-O(1))
        IF CASE-RC NOT = 0 OR DIFF > TOL
            ADD 1 TO FAILED
            DISPLAY "FAIL " CASE-NAME " status " CASE-RC " got " CASE-OUT " want " CASE-O(1)
        END-IF
    ELSE
        IF KIND-GOT NOT = CASE-KIND OR CASE-OUT NOT = SENTINEL
            ADD 1 TO FAILED
            DISPLAY "FAIL " CASE-NAME " status " CASE-RC " want kind " CASE-KIND
        END-IF
    END-IF.

CHECK-GRAY.
    COMPUTE KIND-GOT = FUNCTION MOD(CASE-RC, 256)
    IF CASE-KIND = 0
        IF CASE-RC NOT = 0
            ADD 1 TO FAILED
            DISPLAY "FAIL " CASE-NAME " status " CASE-RC
        ELSE
            PERFORM VARYING I FROM 1 BY 1 UNTIL I > CASE-QLEN
                COMPUTE DIFF = FUNCTION ABS(Q-BUF(I) - CASE-O(I))
                IF DIFF > TOL
                    ADD 1 TO FAILED
                    DISPLAY "FAIL " CASE-NAME " q(" I ") got " Q-BUF(I) " want " CASE-O(I)
                END-IF
            END-PERFORM
        END-IF
    ELSE
        IF KIND-GOT NOT = CASE-KIND
            ADD 1 TO FAILED
            DISPLAY "FAIL " CASE-NAME " status " CASE-RC " want kind " CASE-KIND
        END-IF
    END-IF.
