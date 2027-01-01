
/**
 * @fileoverview Tests for tokens generator
 * @author Nicholas C. Zakas
 */

//-----------------------------------------------------------------------------
// Imports
//-----------------------------------------------------------------------------

import * as momoa_esm from "../dist/momoa.js";
import momoa_cjs from "../dist/momoa.cjs";
import { expect } from "chai";
import json5 from "json5";
//-----------------------------------------------------------------------------
// Data
//-----------------------------------------------------------------------------

const pkgs = {
    cjs: momoa_cjs,
    esm: momoa_esm,
};

const validNumbers = ["1", "1.5", "-1.52", "-0.1", "0.17", "0", "1e5",
    "21e-51", "4e+50"
];

const infinities = ["Infinity", "-Infinity", "+Infinity"];
const nans = ["NaN", "-NaN", "+NaN"];
const validJSON5Numbers = [
    ...validNumbers,
    ...infinities,
    ...nans,
    "+1",
    "0x1", "0Xdecaf", "-0x0123456789abcdefABCDEF",
    ".8675309", "8675309.",
    "-.5", "+.5"
];

const invalidJSON5Numbers = [".", ".e1", "-.", "+.", "-.e1", "+.e1"];
const invalidNumbers = ["01", "-e", ".1", "5.a", "1.e2" ];
const incompleteNumbers = ["5e", "1."];

const jsonWhitespace = ["\t", "\n", "\r", " "];
const json5OnlyWhitespace = [
    "\v", "\f", "\u00A0", "\u2028", "\u2029", "\uFEFF",

    // Unicode category Zs
    "\u1680", "\u2000", "\u2001", "\u2002", "\u2003", "\u2004", "\u2005",
    "\u2006", "\u2007", "\u2008", "\u2009", "\u200A", "\u202F", "\u205F",
    "\u3000"
];

/**
 * Formats a character as a code point for use in test titles.
 * @param {string} c The character to format.
 * @returns {string} The formatted code point, such as U+1680.
 */
function formatCodePoint(c) {
    return `U+${c.charCodeAt(0).toString(16).toUpperCase().padStart(4, "0")}`;
}

const validStrings = [
    "\"\"", "\"\\u005C\"", "\"\\u002F\"", "\"\\u002f\"", "\"/\"",
    "\"\\b\"", "\"\\u0000\\u0001\\u001F\\n\\r\\t\""
];

const json5ValidStrings = [
    ...validStrings,
    "\"\\b\\f\\n\\r\\t\\v\\0\\x0f\\u01fF\\u2028\\u2029\\a\\'\\\"\"",
    "'\\b\\f\\n\\r\\t\\v\\0\\x0f\\u01fF\\u2028\\u2029\\a\\'\\\"'",
    "\"\\u0061\\u0062\"", "\"\\a\\'\\\"\""
];

const invalidStrings = [
    "\"\\u005X\"", "\"\\x\"", "'hello'"
];

const unknownInput = [
    ".", "a"
];

const json5LineContinuations = [
    "'foo\\\nbar'",
    "'foo\\\rbar'",
    "'foo\\\u2028bar'",
    "'foo\\\u2029bar'",
];

const json5RawLineTerminators = ["\n", "\r"];

const json5Identifiers = [
    "foo",
    "foo_bar",
    "foo123",
    "$foo",
    "_foo",
    "f\u00F6\u00F6",
    "ùńîċõďë",
    "\\u0061\\u0062",
    "\u{1D465}",
    "a\u{1D465}b",
    "\u{1D465}\u{1D466}"
];


// copied from syntax.js (must be a better way?)

const LBRACKET = "[";
const RBRACKET = "]";
const LBRACE = "{";
const RBRACE = "}";
const COLON = ":";
const COMMA = ",";

const TRUE = "true";
const FALSE = "false";
const NULL = "null";
const NAN = "NaN";

const knownTokenTypes = new Map([
    [LBRACKET, "LBracket"],
    [RBRACKET, "RBracket"],
    [LBRACE, "LBrace"],
    [RBRACE, "RBrace"],
    [COLON, "Colon"],
    [COMMA, "Comma"],
    [TRUE, "Boolean"],
    [FALSE, "Boolean"],
    [NULL, "Null"],
    [NAN, "NaN"]
]);

//-----------------------------------------------------------------------------
// Helpers
//-----------------------------------------------------------------------------

function assertArrayMatches(actual, expected) {

    actual.forEach((value, i) => {
        expect(value).to.deep.equal(expected[i]);
    });

}

//-----------------------------------------------------------------------------
// Tests
//-----------------------------------------------------------------------------

describe("tokenize()", () => {

    Object.entries(pkgs).forEach(([name, { tokenize }]) => {

        describe(name, () => {

            Object.entries(knownTokenTypes).forEach(([tokenKey, tokenType]) => {
                it("should tokenize " + tokenKey + " correctly", () => {
                    const result = tokenize(tokenKey);
                    assertArrayMatches(result, [
                        {
                            type: tokenType, loc: {
                                start: { line: 1, column: 1, offset: 0 },
                                end: { line: 1, column: tokenKey.length + 1, offset: tokenKey.length }
                            }
                        }
                    ]);
                });

                it("should tokenize " + tokenKey + " correctly with leading white space", () => {
                    const result = tokenize("    " + tokenKey);
                    assertArrayMatches(result, [
                        {
                            type: tokenType, loc: {
                                start: { line: 1, column: 5, offset: 4 },
                                end: { line: 1, column: tokenKey.length + 5, offset: tokenKey.length + 4 }
                            }
                        }
                    ]);
                });

                it("should tokenize " + tokenKey + " correctly with trailing white space", () => {
                    const result = tokenize(tokenKey + "    ");
                    assertArrayMatches(result, [
                        {
                            type: tokenType, loc: {
                                start: { line: 1, column: 1, offset: 0 },
                                end: { line: 1, column: tokenKey.length + 1, offset: tokenKey.length }
                            }
                        }
                    ]);
                });

            });

            validNumbers.forEach(value => {
                it("should tokenize number " + value + " correctly", () => {
                    const result = tokenize(value);
                    assertArrayMatches(result, [
                        {
                            type: "Number", loc: {
                                start: { line: 1, column: 1, offset: 0 },
                                end: { line: 1, column: value.length + 1, offset: value.length }
                            }
                        }
                    ]);
                });
            });

            invalidNumbers.forEach(value => {
                it("should throw an error when invalid number " + value + " is found", () => {
                    expect(() => {
                        tokenize(value);
                    }).to.throw(/Unexpected character/);
                });
            });

            incompleteNumbers.forEach(value => {
                it("should throw an error when incomplete number " + value + " is found", () => {
                    expect(() => {
                        tokenize(value);
                    }).to.throw(/Unexpected end of input/);
                });
            });


            validStrings.forEach(value => {
                it("should tokenize string " + value + " correctly", () => {
                    const result = tokenize(value);
                    assertArrayMatches(result, [
                        {
                            type: "String", loc: {
                                start: { line: 1, column: 1, offset: 0 },
                                end: { line: 1, column: value.length + 1, offset: value.length }
                            }
                        }
                    ]);
                });
            });

            invalidStrings.forEach(value => {
                it("should throw an error when invalid string " + value + " is found", () => {
                    expect(() => {
                        tokenize(value);
                    }).to.throw(/Unexpected character/);
                });
            });

            ["json", "jsonc"].forEach(mode => {
                it(`should reject raw control characters in ${mode} strings`, () => {
                    for (let code = 0; code <= 0x1F; code++) {
                        const value = `"a${String.fromCharCode(code)}b"`;
                        expect(() => tokenize(value, { mode }), `U+${code.toString(16).padStart(4, "0")}`)
                            .to.throw(/Unexpected character/);
                    }
                });
            });

            ["json", "jsonc", "json5"].forEach(mode => {
                it(`should report the CR offset for raw CRLF in ${mode} strings`, () => {
                    let error;

                    try {
                        tokenize("\"a\r\nb\"", { mode });
                    } catch (caught) {
                        error = caught;
                    }

                    expect(error).to.be.an("error");
                    expect(error).to.include({ offset: 2, line: 1, column: 3 });
                });
            });


            unknownInput.forEach(value => {
                it("should throw an error when an unexpected input is found", () => {
                    expect(() => {
                        tokenize(value);
                    }).to.throw("Unexpected character '" + value.charAt(0) + "' found. (1:1)");
                });
            });

            it("should throw an error when an invalid keyword is found", () => {
                expect(() => {
                    tokenize("no");
                }).to.throw("Unexpected identifier 'no' found. (1:1)");
            });

            it("should throw an error when a string isn't closed", () => {
                expect(() => {
                    tokenize("\"no");
                }).to.throw("Unexpected end of input found. (1:4)");
            });

            ["json", "jsonc", "json5"].forEach(mode => {
                const inputs = ["\"\\", "{\"a\": \"\\"];

                if (mode === "json5") {
                    inputs.push("'\\", "{'a': '\\");
                }

                inputs.forEach(text => {
                    it(`should reject an unclosed string ending with a backslash in ${mode}: ${text}`, () => {
                        expect(() => {
                            tokenize(text, { mode });
                        }).to.throw(`Unexpected end of input found. (1:${text.length + 1})`);
                    });
                });
            });

            ["json", "jsonc"].forEach(mode => {
                json5OnlyWhitespace.forEach(c => {
                    it(`should reject JSON5 whitespace character ${formatCodePoint(c)} in ${mode}`, () => {
                        expect(() => {
                            tokenize(`${c}1`, { mode });
                        }).to.throw(`Unexpected character '${c}' found. (1:1)`);
                    });
                });
            });

            describe("JSON5", () => {
                
                it("should tokenize an identifier correctly", () => {
                    const result = tokenize("foo", { mode: "json5" });
                    assertArrayMatches(result, [
                        {
                            type: "Identifier", loc: {
                                start: { line: 1, column: 1, offset: 0 },
                                end: { line: 1, column: 4, offset: 3 }
                            }
                        }
                    ]);
                });

                it("should tokenize a string with escapes correctly", () => {
                    const text = "'\\b\\f\\n\\r\\t\\v\\0\\x0f\\u01fF\\\n\\\r\n\\\r\\\u2028\\\u2029\\a\\'\\\"'";
                    const result = tokenize(text, { mode: "json5" });
                    assertArrayMatches(result, [
                        {
                            type: "String", loc: {
                                start: { line: 1, column: 1, offset: 0 },
                                end: { line: 4, column: 12, offset: 43 }
                            }
                        }
                    ]);
                });

                json5RawLineTerminators.forEach(lineTerminator => {
                    it(`should reject raw ${JSON.stringify(lineTerminator)} in JSON5 strings`, () => {
                        const value = `"a${lineTerminator}b"`;
                        expect(() => tokenize(value, { mode: "json5" })).to.throw(/Unexpected character/);
                    });
                });

                json5LineContinuations.forEach(text => {
                    it(`should tokenize ${text} a string with a line continuation correctly`, () => {
                        const result = tokenize(text, { mode: "json5" });
                        assertArrayMatches(result, [
                            {
                                type: "String", loc: {
                                    start: { line: 1, column: 1, offset: 0 },
                                    end: text.match(/[\r\n]/) 
                                        ? { line: 2 , column: 5, offset: 10 }
                                        : { line: 1, column: 11, offset: 10 }
                                }
                            }
                        ]);
                    });
                });

                json5ValidStrings.forEach(value => {
                    it("should tokenize JSON5 string " + value + " correctly", () => {
                        json5.parse(value);
                        const result = tokenize(value, { mode: "json5" });
                        assertArrayMatches(result, [
                            {
                                type: "String", loc: {
                                    start: { line: 1, column: 1, offset: 0 },
                                    end: { line: 1, column: value.length + 1, offset: value.length }
                                }
                            }
                        ]);
                    });
                });

                it("should tokenize 'foo\\\r\nbar'  with a line continuation correctly", () => {
                    const result = tokenize("'foo\\\r\nbar'", { mode: "json5" });
                    assertArrayMatches(result, [
                        {
                            type: "String", loc: {
                                start: { line: 1, column: 1, offset: 0 },
                                end: { line: 2, column: 5, offset: 11 }
                            }
                        }
                    ]);
                });

                it("should properly skip whitespace", () => {
                    const result = tokenize("{\t\v\f \u00A0\uFEFF\n\r\u2028\u2029\u2003}", { mode: "json5" });
                    assertArrayMatches(result, [
                        {
                            type: "LBrace", loc: {
                                start: { line: 1, column: 1, offset: 0 },
                                end: { line: 1, column: 2, offset: 1 }
                            }
                        },
                        {
                            type: "RBrace", loc: {
                                start: { line: 3, column: 4, offset: 12 },
                                end: { line: 3, column: 5, offset: 13 }
                            }
                        }
                    ]);
                });

                [...jsonWhitespace, ...json5OnlyWhitespace].forEach(c => {
                    it(`should skip whitespace character ${formatCodePoint(c)}`, () => {
                        const text = `${c}1${c}`;

                        expect(json5.parse(text)).to.equal(1);
                        const result = tokenize(text, { mode: "json5" });
                        expect(result.map(token => token.type)).to.deep.equal(["Number"]);
                    });
                });

                validJSON5Numbers.forEach(value => {
                    it("should tokenize JSON5 number " + value + " correctly", () => {
                        json5.parse(value);
                        const result = tokenize(value, { mode: "json5" });
                        assertArrayMatches(result, [
                            {
                                type: "Number", loc: {
                                    start: { line: 1, column: 1, offset: 0 },
                                    end: { line: 1, column: value.length + 1, offset: value.length }
                                }
                            }
                        ]);
                    });
                });

                invalidJSON5Numbers.forEach(value => {
                    it("should throw an error when invalid JSON5 number " + value + " is found", () => {
                        expect(() => json5.parse(value)).to.throw();
                        expect(() => tokenize(value, { mode: "json5" }))
                            .to.throw(/Unexpected (character|end of input)/);
                    });
                });

                json5Identifiers.forEach(value => {
                    it("should tokenize JSON5 identifier " + value + " correctly", () => {
                        const result = tokenize(value, { mode: "json5" });
                        assertArrayMatches(result, [
                            {
                                type: "Identifier", loc: {
                                    start: { line: 1, column: 1, offset: 0 },
                                    end: { line: 1, column: value.length + 1, offset: value.length }
                                }
                            }
                        ]);
                    });
                });

                it("should throw an error with the full character when an identifier starts with an invalid astral character", () => {
                    expect(() => {
                        tokenize("{ 🎉: 1 }", { mode: "json5" });
                    }).to.throw("Unexpected character '🎉' found. (1:3)");
                });

                it("should throw an error with the full character when an identifier contains an invalid astral character", () => {
                    expect(() => {
                        tokenize("{ a🎉: 1 }", { mode: "json5" });
                    }).to.throw("Unexpected character '🎉' found. (1:4)");
                });

                it("should throw an error when a JSON5 identifier starts with a unicode sequence for whitespace", () => {
                    expect(() => {
                        tokenize("\\u0020foo", { mode: "json5" });
                    }).to.throw("Unexpected character '\\' found. (1:1)");
                });

                it("should throw an error when a JSON5 identifier starts with a unicode sequence for a backslash", () => {
                    expect(() => {
                        tokenize("\\u005cfoo", { mode: "json5" });
                    }).to.throw("Unexpected character '\\' found. (1:1)");
                });

                it("should throw an error when a JSON5 identifier contains a unicode sequence for a backslash", () => {
                    expect(() => {
                        tokenize("{ foo\\u005Cbar: 1 }", { mode: "json5" });
                    }).to.throw("Unexpected character '\\' found. (1:6)");
                });

                it("should throw an error when a JSON5 identifier contains a unicode sequence for whitespace", () => {
                    expect(() => {
                        tokenize("{ foo\\u0020bar: 1 }", { mode: "json5" });
                    }).to.throw("Unexpected character ' ' found. (1:6)");
                });

            });

            describe("Comments", () => {

                describe("Line Comments", () => {

                    it("should throw an error when a line comment is found and comments aren't enabled", () => {
                        expect(() => {
                            tokenize("// foo");
                        }).to.throw("Unexpected character '/' found. (1:1)");
                    });


                    it("should correctly tokenize when a line comment is found and comments are enabled", () => {
                        const result = tokenize("// foo", { mode: "jsonc" });
                        assertArrayMatches(result, [
                            {
                                type: "LineComment",
                                loc: {
                                    start: { line: 1, column: 1, offset: 0 },
                                    end: { line: 1, column: 7, offset: 6 }
                                }
                            }
                        ]);
                    });

                    [
                        ["U+2028", "\u2028"],
                        ["U+2029", "\u2029"]
                    ].forEach(([label, separator]) => {
                        const text = `// foo${separator}5`;

                        it(`should end a JSON5 line comment before ${label}`, () => {
                            const result = tokenize(text, { mode: "json5", ranges: true });
                            expect(result.map(token => token.type)).to.deep.equal(["LineComment", "Number"]);
                            expect(result[0].range).to.deep.equal([0, 6]);
                            expect(result[0].loc.end).to.deep.equal({ line: 1, column: 7, offset: 6 });
                            expect(result[1].range).to.deep.equal([7, 8]);
                            expect(result[1].loc.start).to.deep.equal({ line: 1, column: 8, offset: 7 });
                        });

                        it(`should keep ${label} inside a JSONC line comment`, () => {
                            const result = tokenize(text, { mode: "jsonc", ranges: true });
                            expect(result).to.have.lengthOf(1);
                            expect(result[0].type).to.equal("LineComment");
                            expect(result[0].range).to.deep.equal([0, text.length]);
                        });
                    });

                    it("should correctly tokenize when a line comment is found inside an array and comments are enabled", () => {
                        const result = tokenize("[// foo\n5]", { mode: "jsonc" });
                        assertArrayMatches(result, [
                            {
                                type: "LBracket", loc: {
                                    start: { line: 1, column: 1, offset: 0 },
                                    end: { line: 1, column: 2, offset: 1 }
                                }
                            },
                            {
                                type: "LineComment",
                                loc: {
                                    start: { line: 1, column: 2, offset: 1 },
                                    end: { line: 1, column: 8, offset: 7 }
                                }
                            },
                            {
                                type: "Number", loc: {
                                    start: { line: 2, column: 1, offset: 8 },
                                    end: { line: 2, column: 2, offset: 9 }
                                }
                            },
                            {
                                type: "RBracket", loc: {
                                    start: { line: 2, column: 2, offset: 9 },
                                    end: { line: 2, column: 3, offset: 10 }
                                }
                            }
                        ]);
                    });

                });

                describe("Block Comments", () => {

                    it("should throw an error when a block comment is found and comments aren't enabled", () => {
                        expect(() => {
                            tokenize("/* foo */");
                        }).to.throw("Unexpected character '/' found. (1:1)");
                    });

                    it("should throw an error when a block comment is started and not finished", () => {
                        expect(() => {
                            tokenize("/* foo ", { mode: "jsonc" });
                        }).to.throw("Unexpected end of input found. (1:8)");
                    });

                    it("should correctly tokenize when a block comment is found and comments are enabled", () => {
                        const result = tokenize("/* foo\nbar*/", { mode: "jsonc" });
                        assertArrayMatches(result, [
                            {
                                type: "BlockComment",
                                loc: {
                                    start: { line: 1, column: 1, offset: 0 },
                                    end: { line: 2, column: 6, offset: 12 }
                                }
                            }
                        ]);
                    });

                    it("should correctly tokenize when a block comment is found inside an array and comments are enabled", () => {
                        const result = tokenize("[/* foo\n*/5]", { mode: "jsonc" });
                        assertArrayMatches(result, [
                            {
                                type: "LBracket", loc: {
                                    start: { line: 1, column: 1, offset: 0 },
                                    end: { line: 1, column: 2, offset: 1 }
                                }
                            },
                            {
                                type: "BlockComment",
                                loc: {
                                    start: { line: 1, column: 2, offset: 1 },
                                    end: { line: 2, column: 3, offset: 10 }
                                }
                            },
                            {
                                type: "Number", loc: {
                                    start: { line: 2, column: 3, offset: 10 },
                                    end: { line: 2, column: 4, offset: 11 }
                                }
                            },
                            {
                                type: "RBracket", loc: {
                                    start: { line: 2, column: 4, offset: 11 },
                                    end: { line: 2, column: 5, offset: 12 }
                                }
                            }
                        ]);
                    });


                });

            });

            it("should tokenize array when there are multiple values", () => {
                const result = tokenize("[1, true, null, false]");
                assertArrayMatches(result, [
                    {
                        type: "LBracket", loc: {
                            start: { line: 1, column: 1, offset: 0 },
                            end: { line: 1, column: 2, offset: 1 }
                        }
                    },
                    {
                        type: "Number", loc: {
                            start: { line: 1, column: 2, offset: 1 },
                            end: { line: 1, column: 3, offset: 2 }
                        }
                    },
                    {
                        type: "Comma", loc: {
                            start: { line: 1, column: 3, offset: 2 },
                            end: { line: 1, column: 4, offset: 3 }
                        }
                    },
                    {
                        type: "Boolean", loc: {
                            start: { line: 1, column: 5, offset: 4 },
                            end: { line: 1, column: 9, offset: 8 }
                        }
                    },
                    {
                        type: "Comma", loc: {
                            start: { line: 1, column: 9, offset: 8 },
                            end: { line: 1, column: 10, offset: 9 }
                        }
                    },
                    {
                        type: "Null", loc: {
                            start: { line: 1, column: 11, offset: 10 },
                            end: { line: 1, column: 15, offset: 14 }
                        }
                    },
                    {
                        type: "Comma", loc: {
                            start: { line: 1, column: 15, offset: 14 },
                            end: { line: 1, column: 16, offset: 15 }
                        }
                    },
                    {
                        type: "Boolean", loc: {
                            start: { line: 1, column: 17, offset: 16 },
                            end: { line: 1, column: 22, offset: 21 }
                        }
                    },
                    {
                        type: "RBracket", loc: {
                            start: { line: 1, column: 22, offset: 21 },
                            end: { line: 1, column: 23, offset: 22 }
                        }
                    }
                ]);
            });

            it("should tokenize object when there are multiple properties", () => {
                const result = tokenize("{\"foo\":1, \"bar\": true}");
                assertArrayMatches(result, [
                    {
                        type: "LBrace", loc: {
                            start: { line: 1, column: 1, offset: 0 },
                            end: { line: 1, column: 2, offset: 1 }
                        }
                    },
                    {
                        type: "String", loc: {
                            start: { line: 1, column: 2, offset: 1 },
                            end: { line: 1, column: 7, offset: 6 }
                        }
                    },
                    {
                        type: "Colon", loc: {
                            start: { line: 1, column: 7, offset: 6 },
                            end: { line: 1, column: 8, offset: 7 }
                        }
                    },
                    {
                        type: "Number", loc: {
                            start: { line: 1, column: 8, offset: 7 },
                            end: { line: 1, column: 9, offset: 8 }
                        }
                    },
                    {
                        type: "Comma", loc: {
                            start: { line: 1, column: 9, offset: 8 },
                            end: { line: 1, column: 10, offset: 9 }
                        }
                    },
                    {
                        type: "String", loc: {
                            start: { line: 1, column: 11, offset: 10 },
                            end: { line: 1, column: 16, offset: 15 }
                        }
                    },
                    {
                        type: "Colon", loc: {
                            start: { line: 1, column: 16, offset: 15 },
                            end: { line: 1, column: 17, offset: 16 }
                        }
                    },
                    {
                        type: "Boolean", loc: {
                            start: { line: 1, column: 18, offset: 17 },
                            end: { line: 1, column: 22, offset: 21 }
                        }
                    },
                    {
                        type: "RBrace", loc: {
                            start: { line: 1, column: 22, offset: 21 },
                            end: { line: 1, column: 23, offset: 22 }
                        }
                    }
                ]);
            });

            it("should tokenize objects differently when they have different line endings", () => {
                const result1 = tokenize("{\n\n\"b\": 2}");
                const result2 = tokenize("{\r\n\r\n\"b\": 2}");
                assertArrayMatches(result1, [
                    {
                        type: "LBrace",
                        loc: {
                            start: { line: 1, column: 1, offset: 0 },
                            end: { line: 1, column: 2, offset: 1 }
                        }
                    },
                    {
                        type: "String",
                        loc: {
                            start: { line: 3, column: 1, offset: 3 },
                            end: { line: 3, column: 4, offset: 6 }
                        }
                    },
                    {
                        type: "Colon",
                        loc: {
                            start: { line: 3, column: 4, offset: 6 },
                            end: { line: 3, column: 5, offset: 7 }
                        }
                    },
                    {
                        type: "Number",
                        loc: {
                            start: { line: 3, column: 6, offset: 8 },
                            end: { line: 3, column: 7, offset: 9 }
                        }
                    },
                    {
                        type: "RBrace",
                        loc: {
                            start: { line: 3, column: 7, offset: 9 },
                            end: { line: 3, column: 8, offset: 10 }
                        }
                    }
                ]);

                assertArrayMatches(result2, [
                    {
                        type: "LBrace",
                        loc: {
                            start: { line: 1, column: 1, offset: 0 },
                            end: { line: 1, column: 2, offset: 1 }
                        }
                    },
                    {
                        type: "String",
                        loc: {
                            start: { line: 3, column: 1, offset: 5 },
                            end: { line: 3, column: 4, offset: 8 }
                        }
                    },
                    {
                        type: "Colon",
                        loc: {
                            start: { line: 3, column: 4, offset: 8 },
                            end: { line: 3, column: 5, offset: 9 }
                        }
                    },
                    {
                        type: "Number",
                        loc: {
                            start: { line: 3, column: 6, offset: 10 },
                            end: { line: 3, column: 7, offset: 11 }
                        }
                    },
                    {
                        type: "RBrace",
                        loc: {
                            start: { line: 3, column: 7, offset: 11 },
                            end: { line: 3, column: 8, offset: 12 }
                        }
                    }
                ]);
            });


            describe("Multi-byte Characters", () => {

                // Offsets and columns are UTF-16 code units, so offsets can be
                // used with String#slice(). The Rust package uses UTF-8 byte
                // offsets instead but reports the same lines and columns.

                [
                    ["\"café\"", 7, 6],
                    ["\"₹100\"", 7, 6],
                    ["\"hi🎉\"", 7, 6],
                    ["\"héllo ₹100 🎉\"", 16, 15]
                ].forEach(([text, endColumn, endOffset]) => {
                    it(`should tokenize ${text} with UTF-16 columns and offsets`, () => {
                        const result = tokenize(text);
                        assertArrayMatches(result, [
                            {
                                type: "String",
                                loc: {
                                    start: { line: 1, column: 1, offset: 0 },
                                    end: { line: 1, column: endColumn, offset: endOffset }
                                }
                            }
                        ]);
                        expect(text.slice(result[0].loc.start.offset, result[0].loc.end.offset)).to.equal(text);
                    });
                });

                it("should tokenize tokens after multi-byte strings", () => {
                    const text = "{\"Café\":\"Malé\"}";
                    const result = tokenize(text);
                    const texts = result.map(token => text.slice(token.loc.start.offset, token.loc.end.offset));

                    expect(texts).to.deep.equal(["{", "\"Café\"", ":", "\"Malé\"", "}"]);
                    expect(result[2].loc.start).to.deep.equal({ line: 1, column: 8, offset: 7 });
                    expect(result[4].loc.end).to.deep.equal({ line: 1, column: 16, offset: 15 });
                });

                it("should tokenize line comments with multi-byte characters", () => {
                    const text = "// 🎉 é\n\"x\"";
                    const result = tokenize(text, { mode: "jsonc" });
                    assertArrayMatches(result, [
                        {
                            type: "LineComment",
                            loc: {
                                start: { line: 1, column: 1, offset: 0 },
                                end: { line: 1, column: 8, offset: 7 }
                            }
                        },
                        {
                            type: "String",
                            loc: {
                                start: { line: 2, column: 1, offset: 8 },
                                end: { line: 2, column: 4, offset: 11 }
                            }
                        }
                    ]);
                    expect(text.slice(result[0].loc.start.offset, result[0].loc.end.offset)).to.equal("// 🎉 é");
                });

                it("should tokenize block comments with multi-byte characters", () => {
                    const text = "/* 🎉\né */\"x\"";
                    const result = tokenize(text, { mode: "jsonc" });
                    assertArrayMatches(result, [
                        {
                            type: "BlockComment",
                            loc: {
                                start: { line: 1, column: 1, offset: 0 },
                                end: { line: 2, column: 5, offset: 10 }
                            }
                        },
                        {
                            type: "String",
                            loc: {
                                start: { line: 2, column: 5, offset: 10 },
                                end: { line: 2, column: 8, offset: 13 }
                            }
                        }
                    ]);
                    expect(text.slice(result[0].loc.start.offset, result[0].loc.end.offset)).to.equal("/* 🎉\né */");
                });

                it("should report UTF-16 columns for an incomplete multi-byte string", () => {
                    expect(() => tokenize("\"a🎉b")).to.throw("Unexpected end of input found. (1:6)");
                });
            });
        });
    });
});
