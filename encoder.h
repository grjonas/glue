#ifndef ENCODER_H
#define ENCODER_H

#include "inferer.h"

typedef uint8_t Byte;
typedef uint32_t Instr;

typedef enum
{
    OPERAND_SIZE_8 ,
    OPERAND_SIZE_16,
    OPERAND_SIZE_32,
    OPERAND_SIZE_64,
}
OperandSize;

typedef enum
{
    REGISTER_A,
    REGISTER_B,
    REGISTER_C,
    // REGISTER_D,
}
Register;

typedef struct
{
    // Memory manipulation
    OPCODE_MOV

    // Unary
    OPCODE_NEG,
    OPCODE_NOT,

    // Binary
    OPCODE_ADD,
    OPCODE_SUB,
    OPCODE_MUL,
    OPCODE_DIV,
    OPCODE_MOD,
    OPCODE_AND,
    OPCODE_OR ,
}
OpCode;

extern void encoder_encode_stmt();

#endif
