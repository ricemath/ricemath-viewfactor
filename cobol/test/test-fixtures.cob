*> Replays the fixture cases (binary file made by cobol/gen.py) against the C library.
*> Usage: test-fixtures CASEFILE
IDENTIFICATION DIVISION.
PROGRAM-ID. TEST-FIXTURES.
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
   05 CASE-NAME   PIC X(48).
   05 CASE-N      PIC S9(18) COMP-5.
   05 CASE-KIND   PIC S9(18) COMP-5.
   05 CASE-ARG    COMP-2 OCCURS 9.
   05 CASE-O      COMP-2.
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
01 SHIELDS     PIC 9(9) COMP-5.
01 CASE-LEN    PIC 9(18) COMP-5.
01 TOTAL       PIC 9(9) VALUE 0.
01 FAILED      PIC 9(9) VALUE 0.
01 KIND-GOT    PIC S9(9) COMP-5.
01 NULL-PTR    USAGE POINTER VALUE NULL.
01 ONE-ARG     COMP-2 VALUE 1.0.
01 VER-PTR     USAGE POINTER.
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
    PERFORM EXTRA-CHECKS
    DISPLAY TOTAL " cases, " FAILED " failed"
    IF FAILED > 0 OR TOTAL = 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

RUN-CASE.
    ADD 1 TO TOTAL
    MOVE SENTINEL TO CASE-OUT
    MOVE CASE-N TO CASE-LEN
    EVALUATE CASE-NAME
        COPY dispatch.
        WHEN "shielded_plates_exchange"
            MOVE CASE-ARG(4) TO SHIELDS
            CALL "rm_viewfactor_shielded_plates_exchange"
                USING BY VALUE CASE-ARG(1) CASE-ARG(2) CASE-ARG(3) SHIELDS
                BY REFERENCE CASE-OUT RM-DETAIL RETURNING CASE-RC
        WHEN "summation_remainder"
            CALL "rm_viewfactor_summation_remainder"
                USING BY REFERENCE CASE-ARG(1) BY VALUE CASE-LEN
                BY REFERENCE CASE-OUT RM-DETAIL RETURNING CASE-RC
        WHEN "parallel_rectangles_offset"
            CALL "rm_viewfactor_parallel_rectangles_offset"
                USING BY REFERENCE CASE-ARG(1) CASE-ARG(5)
                BY VALUE CASE-ARG(9)
                BY REFERENCE CASE-OUT RM-DETAIL RETURNING CASE-RC
        WHEN OTHER
            DISPLAY "no call for " CASE-NAME
            MOVE -1 TO CASE-RC
    END-EVALUATE
    COMPUTE KIND-GOT = FUNCTION MOD(CASE-RC, 256)
    IF CASE-KIND = 0
        COMPUTE TOL = CASE-K * EPS * CASE-SCALE
        COMPUTE DIFF = FUNCTION ABS(CASE-OUT - CASE-O)
        IF CASE-RC NOT = 0 OR DIFF > TOL
            ADD 1 TO FAILED
            DISPLAY "FAIL " CASE-NAME " status " CASE-RC " got " CASE-OUT " want " CASE-O
        END-IF
    ELSE
        IF KIND-GOT NOT = CASE-KIND OR CASE-OUT NOT = SENTINEL
            ADD 1 TO FAILED
            DISPLAY "FAIL " CASE-NAME " status " CASE-RC " want kind " CASE-KIND
        END-IF
    END-IF.

EXTRA-CHECKS.
    *> A null output pointer gives a status, not a stop.
    ADD 1 TO TOTAL
    CALL "rm_viewfactor_cylinder_end_to_end"
        USING BY VALUE ONE-ARG ONE-ARG BY VALUE NULL-PTR BY REFERENCE RM-DETAIL
        RETURNING CASE-RC
    IF FUNCTION MOD(CASE-RC, 256) NOT = RM-VIEWFACTOR-NULL-POINTER
        ADD 1 TO FAILED
        DISPLAY "FAIL null output status " CASE-RC
    END-IF
    *> Code 257 is kind 1 at position 0.
    ADD 1 TO TOTAL
    CALL "rm_viewfactor_error_kind" USING BY VALUE 257 RETURNING CASE-RC
    IF CASE-RC NOT = RM-VIEWFACTOR-INVALID-INPUT
        ADD 1 TO FAILED
        DISPLAY "FAIL error_kind " CASE-RC
    END-IF
    *> The version string is not null.
    ADD 1 TO TOTAL
    CALL "rm_viewfactor_version" RETURNING VER-PTR
    IF VER-PTR = NULL
        ADD 1 TO FAILED
        DISPLAY "FAIL version is null"
    END-IF.
