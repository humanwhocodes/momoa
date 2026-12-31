
/**
 * @fileoverview Tests for parser
 * @author Nicholas C. Zakas
 */

//-----------------------------------------------------------------------------
// Imports
//-----------------------------------------------------------------------------

import * as momoa_esm from "../dist/momoa.js";
import momoa_cjs from "../dist/momoa.cjs";
import fs from "fs";
import path from "path";
import { expect } from "chai";
import json5 from "json5";

//-----------------------------------------------------------------------------
// Data
//-----------------------------------------------------------------------------

const pkgs = {
    cjs: momoa_cjs,
    esm: momoa_esm,
};

//-----------------------------------------------------------------------------
// Tests
//-----------------------------------------------------------------------------

describe("parse()", () => {

    Object.entries(pkgs).forEach(([name, { parse }]) => {

        describe(name, () => {

            describe("error", () => {
                it("should throw an error when input is empty", () => {
                    expect(() => {
                        parse("");
                    }).to.throw("Unexpected end of input found.");
                });

                it("should throw an error when input is only whitespace", () => {
                    expect(() => {
                        parse("   ");
                    }).to.throw("Unexpected end of input found.");
                });

                it("should throw an error when an unexpected token is found", () => {
                    const text = "\"hi\"123";

                    expect(() => {
                        parse(text);
                    }).to.throw("Unexpected token Number found.");
                });

                it("should throw an error when a string isn't closed", () => {
                    const text = "\"hi";

                    expect(() => {
                        parse(text);
                    }).to.throw("Unexpected end of input found.");
                });

                ["json", "jsonc", "json5"].forEach(mode => {
                    const inputs = ["\"\\", "{\"a\": \"\\"];

                    if (mode === "json5") {
                        inputs.push("'\\", "{'a': '\\");
                    }

                    inputs.forEach(text => {
                        it(`should reject an unclosed string ending with a backslash in ${mode}: ${text}`, () => {
                            expect(() => {
                                parse(text, { mode });
                            }).to.throw(`Unexpected end of input found. (1:${text.length + 1})`);
                        });
                    });
                });

                it("should throw an error when an embedded string isn't closed", () => {
                    const text = `{
        "key": [1, 2, {"key: 1}]
        }`;

                    expect(() => {
                        parse(text);
                    }).to.throw(/Unexpected character/);
                });

                it("should throw an error when there is a dangling comma", () => {
                    const text = `{
        "key1": 1,
        }`;

                    expect(() => {
                        parse(text);
                    }).to.throw("Unexpected token RBrace found.");
                });

                it("should throw an error when there is a dangling comma in an array", () => {
                    const text = `[
        1,
        ]`;

                    expect(() => {
                        parse(text);
                    }).to.throw("Unexpected token RBracket found.");
                });

                it("should throw an error when an object isn't closed", () => {
                    const text = "{\"foo\": \"bar\"";

                    expect(() => {
                        parse(text);
                    }).to.throw("Unexpected end of input found.");
                });

                it("should throw an error when an object with one complete property isn't closed", () => {
                    const text = "{\"foo\": \"bar\", \"baz\": 1";

                    expect(() => {
                        parse(text);
                    }).to.throw("Unexpected end of input found.");
                });

                it("should throw an error when an object doesn't have a comma after the first property", () => {
                    const text = "{\"foo\": \"bar\" \"baz\": 1}";

                    expect(() => {
                        parse(text);
                    }).to.throw("Unexpected token String found.");
                });

                it("should throw an error when an object doesn't have a comma after the first property and has an identifier in the second property key", () => {
                    const text = "{\"foo\": \"bar\" baz: 1}";

                    expect(() => {
                        parse(text);
                    }).to.throw("Unexpected character 'b' found.");
                });

                it("should throw an error when an object doesn't have a comma after the first property and has an identifier in the second property value", () => {
                    const text = "{\"foo\": \"bar\" \"baz\": c}";

                    expect(() => {
                        parse(text);
                    }).to.throw("Unexpected token String found.");
                });

                it("should throw an error when a dangling comma is found in json mode", () => {
                    const text = "{\"foo\": \"bar\",}";

                    expect(() => {
                        parse(text);
                    }).to.throw("Unexpected token RBrace found.");
                });

                it("should throw an error when a dangling comma is found in jsonc mode", () => {
                    const text = "{\"foo\": \"bar\",}";

                    expect(() => {
                        parse(text, { mode: "jsonc" });
                    }).to.throw("Unexpected token RBrace found.");
                });

                ["json", "jsonc"].forEach(mode => {
                    it(`should reject raw control characters in ${mode} strings`, () => {
                        for (let code = 0; code <= 0x1F; code++) {
                            const text = `"a${String.fromCharCode(code)}b"`;
                            expect(() => parse(text, { mode }), `U+${code.toString(16).padStart(4, "0")}`)
                                .to.throw(/Unexpected character/);
                        }
                    });

                    it(`should reject a decimal point without fractional digits in ${mode}`, () => {
                        expect(() => parse("1.", { mode })).to.throw("Unexpected end of input found. (1:3)");
                        expect(() => parse("1.e2", { mode })).to.throw("Unexpected character 'e' found. (1:3)");
                    });
                });

                ["json", "jsonc", "json5"].forEach(mode => {
                    it(`should report the CR offset for raw CRLF in ${mode} strings`, () => {
                        let error;

                        try {
                            parse("\"a\r\nb\"", { mode });
                        } catch (caught) {
                            error = caught;
                        }

                        expect(error).to.be.an("error");
                        expect(error).to.include({ offset: 2, line: 1, column: 3 });
                    });
                });

                describe("JSON5", () => {
                    ["\n", "\r"].forEach(lineTerminator => {
                        it(`should reject raw ${JSON.stringify(lineTerminator)} in JSON5 strings`, () => {
                            const text = `"a${lineTerminator}b"`;
                            expect(() => parse(text, { mode: "json5" })).to.throw(/Unexpected character/);
                        });
                    });

                    [
                        ["\"\\1\"", "1", 3],
                        ["\"\\9\"", "9", 3],
                        ["'a\\5'", "5", 4],
                        ["\"\\00\"", "0", 4],
                        ["\"\\01\"", "1", 4]
                    ].forEach(([text, digit, column]) => {
                        it(`should throw an error for an invalid digit escape: ${text}`, () => {
                            expect(() => parse(text, { mode: "json5" }))
                                .to.throw(`Unexpected character '${digit}' found. (1:${column})`);
                        });
                    });

                    it("should parse a NUL escape that isn't followed by a digit", () => {
                        const result = parse("'\\0a\\0\\x31'", { mode: "json5" });
                        expect(result.body.value).to.equal("\0a\x001");
                    });

                    it("should reject digitless leading decimals", () => {
                        [".", ".e1", "-.", "+.", "-.e1", "+.e1"].forEach(text => {
                            expect(() => parse(text, { mode: "json5" }), text)
                                .to.throw(/Unexpected (character|end of input)/);
                        });
                    });

                    it("should throw an error when +NaN is used as a property key", () => {
                        const text = "{ +NaN: 1 }";

                        expect(() => {
                            parse(text, { mode: "json5" });
                        }).to.throw("Unexpected token Number found.");
                    });

                    it("should throw an error when -Infinity is used as a property key", () => {
                        const text = "{ -Infinity: 1 }";

                        expect(() => {
                            parse(text, { mode: "json5" });
                        }).to.throw("Unexpected token Number found.");
                    });

                    it("should throw an error when 123 is used as a property key", () => {
                        const text = "{ 123: 1 }";

                        expect(() => {
                            parse(text, { mode: "json5" });
                        }).to.throw("Unexpected token Number found.");
                    });

                    it("should throw an error when +NaN is used as a property key", () => {
                        const text = "{ +NaN: 1 }";
                        
                        expect(() => {
                            parse(text, { mode: "json5" });
                        }).to.throw("Unexpected token Number found.");
                    });

                    it("should throw an error when -NaN is used as a property key", () => {
                        const text = "{ -NaN: 1 }";

                        expect(() => {
                            parse(text, { mode: "json5" });
                        }).to.throw("Unexpected token Number found.");
                    });

                    it("should throw an error when +Infinity is used as a property key", () => {
                        const text = "{ +Infinity: 1 }";
                        
                        expect(() => {
                            parse(text, { mode: "json5" });
                        }).to.throw("Unexpected token Number found.");
                    });

                    it("should throw an error when -Infinity is used as a property key", () => {
                        const text = "{ -Infinity: 1 }";

                        expect(() => {
                            parse(text, { mode: "json5" });
                        }).to.throw("Unexpected token Number found.");
                    });

                });
            });

            describe("tokens", () => {
                it("should not return a tokens array", () => {
                    const text = "\"hi\"";
                    const result = parse(text);
                    expect(result.tokens).be.undefined;
                });

                it("should return a tokens array", () => {
                    const text = "\"hi\"";
                    const result = parse(text, { tokens: true });
                    expect(result.tokens).to.deep.equal([
                        {
                            type: "String",
                            loc: {
                                start: { line: 1, column: 1, offset: 0 },
                                end: { line: 1, column: 5, offset: 4 }
                            }
                        }
                    ]);
                });

            });

            describe("JSON5", () => {
                it("should always allow dangling commas in json5 mode", () => {
                    const text = "{\"foo\": \"bar\",}";
                    const result = parse(text, { mode: "json5", allowTrailingCommas: false });

                    expect(result).to.be.an("object");
                });

                [
                    ["U+2028", "\u2028"],
                    ["U+2029", "\u2029"]
                ].forEach(([label, separator]) => {
                    it(`should parse a number after a line comment ending at ${label}`, () => {
                        const result = parse(`// foo${separator}5`, { mode: "json5" });
                        expect(result.body.value).to.equal(5);
                    });
                });

                ["{\u200C: 1}", "{\u200D: 1}"].forEach(text => {
                    it(`should reject ZWNJ/ZWJ as the first identifier character in ${JSON.stringify(text)}`, () => {
                        expect(() => parse(text, { mode: "json5" })).to.throw(/Unexpected character/);
                    });
                });

                it("should allow ZWNJ/ZWJ inside a json5 identifier", () => {
                    const text = "{ a\u200Cb: 1, c\u200Dd: 2 }";
                    const result = parse(text, { mode: "json5" });

                    expect(result.body.members.map(member => member.name.name)).to.deep.equal([
                        "a\u200Cb",
                        "c\u200Dd"
                    ]);
                });

                ["0x1.", "0x1.5", "0xF.0", "+0x1.5", "-0x1.5", "[0x1.5]"].forEach(text => {
                    it(`should throw an error when a hex number has a decimal point: ${text}`, () => {
                        expect(() => parse(text, { mode: "json5" }))
                            .to.throw(`Unexpected character '.' found. (1:${text.indexOf(".") + 1})`);
                    });
                });

                it("should parse a negative hex number correctly", () => {
                    const text = "-0x1";
                    const result = parse(text, { mode: "json5" });
                    expect(result.body.value).to.equal(-1);
                });

                it("should parse a positive hex number correctly", () => {
                    const text = "+0x1";
                    const result = parse(text, { mode: "json5" });
                    expect(result.body.value).to.equal(1);
                });

                [
                    ["-.5", -0.5],
                    ["+.5", 0.5]
                ].forEach(([text, expected]) => {
                    it(`should parse JSON5 number ${text} correctly`, () => {
                        const result = parse(text, { mode: "json5" });
                        expect(result.body.value).to.equal(expected);
                        expect(result.body.value).to.equal(json5.parse(text));
                    });
                });

                it("should parse an unsigned hex number correctly", () => {
                    const text = "0x1";
                    const result = parse(text, { mode: "json5" });
                    expect(result.body.value).to.equal(1);
                });

                it("should parse unquoted property names with astral characters", () => {
                    const text = "{ a\u{1D465}b: 1 }";
                    const expected = json5.parse(text);
                    const result = parse(text, { mode: "json5", ranges: true });
                    const name = result.body.members[0].name;
                    expect(name.name).to.equal(Object.keys(expected)[0]);
                    expect(name.loc).to.deep.equal({
                        start: { line: 1, column: 3, offset: 2 },
                        end: { line: 1, column: 7, offset: 6 }
                    });
                    expect(text.slice(...name.range)).to.equal("a\u{1D465}b");
                });

                ["true", "false", "null"].forEach(keyword => {
                    it(`should parse \`${keyword}\` as an unquoted property name`, () => {
                        const text = `{ ${keyword}: 1 }`;
                        const expected = json5.parse(text);
                        const result = parse(text, { mode: "json5" });
                        const name = result.body.members[0].name;
                        expect(name.type).to.equal("Identifier");
                        expect(name.name).to.equal(Object.keys(expected)[0]);
                    });
                });

                it("should unescape unquoted property names", () => {
                    const text = "{ f\\u006fo: 1 }";
                    const expected = json5.parse(text);
                    const result = parse(text, { mode: "json5" });
                    expect(result.body.members[0].name.name).to.equal(Object.keys(expected)[0]);
                });

                it("should unescape unquoted property names", () => {
                    const text = "{ f\\u006Fo: 1 }";
                    const expected = json5.parse(text);
                    const result = parse(text, { mode: "json5" });
                    expect(result.body.members[0].name.name).to.equal(Object.keys(expected)[0]);
                });
            });

            describe("fixtures", () => {

                describe("Without range", () => {                    
                    const astsPath = "../fixtures/asts";
                    fs.readdirSync(astsPath).forEach(fileName => {
    
                        const filePath = path.join(astsPath, fileName);
                        const contents = fs.readFileSync(filePath, "utf8").replace(/\r/g, "");
                        const separatorIndex = contents.indexOf("---");
                        
                        it(`Test in ${fileName} should parse correctly`, () => {
                            const text = contents.slice(0, separatorIndex).replace(/\n$/, "");
                            const json = contents.slice(separatorIndex + 4).trim();
                            const expected = JSON.parse(json);
                            let mode = "json";
                            if (fileName.includes("jsonc")) {
                                mode = "jsonc";
                            } else if (fileName.includes("json5")) {
                                mode = "json5";
                            }

                            const allowTrailingCommas = fileName.includes("trailing-comma");
                            const result = parse(text, { mode, tokens: true, allowTrailingCommas });
                            expect(result).to.deep.equal(expected);
                        });
                    });
                });

                describe("With range", () => {                    
                    const astsPath = "../fixtures/asts-with-range";
                    fs.readdirSync(astsPath).forEach(fileName => {
    
                        const filePath = path.join(astsPath, fileName);
                        const contents = fs.readFileSync(filePath, "utf8").replace(/\r/g, "");
                        const separatorIndex = contents.indexOf("---");
    
                        it(`Test in ${fileName} should parse correctly`, () => {
                            const text = contents.slice(0, separatorIndex).replace(/\n$/, "");
                            const json = contents.slice(separatorIndex + 4).trim();
                            const expected = JSON.parse(json);
                            let mode = "json";
                            if (fileName.includes("jsonc")) {
                                mode = "jsonc";
                            } else if (fileName.includes("json5")) {
                                mode = "json5";
                            }
                            const allowTrailingCommas = fileName.includes("trailing-comma");
                            const result = parse(text, { mode, ranges: true, tokens: true, allowTrailingCommas });
                            expect(result).to.deep.equal(expected);
                        });
                    });
                });

            });

            describe("JSON5 identifiers", () => {
                const { valid, invalid } = JSON.parse(fs.readFileSync("../fixtures/json5-identifiers.json", "utf8"));

                // check both the escaped and the literal characters
                const getNames = escaped => [escaped, JSON.parse(`"${escaped}"`)];

                valid.forEach(escaped => {
                    it(`should accept ${escaped} as a property name`, () => {
                        getNames(escaped).forEach(name => {
                            const result = parse(`{${name}:1}`, { mode: "json5" });
                            expect(result.body.members[0].name.name).to.equal(JSON.parse(`"${escaped}"`));
                        });
                    });
                });

                invalid.forEach(escaped => {
                    it(`should reject ${escaped} as a property name`, () => {
                        getNames(escaped).forEach(name => {
                            expect(() => {
                                parse(`{${name}:1}`, { mode: "json5" });
                            }).to.throw(/Unexpected character/);
                        });
                    });
                });
            });

            describe("Strings", () => {
                it("should parse strings with multi-byte characters", () => {
                    const text = "{\n  \"Café\": \"Malé\",\n  \"Items\": { \"Espresso\": \"€3\", \"Party\": \"🎉\" }\n}";
                    const result = parse(text);

                    // offsets and columns are UTF-16 code units
                    expect(result.loc.end).to.deep.equal({ line: 4, column: 2, offset: text.length });

                    const [first, items] = result.body.members;
                    expect(first.name.value).to.equal("Café");
                    expect(first.value.value).to.equal("Malé");
                    expect(text.slice(first.value.loc.start.offset, first.value.loc.end.offset)).to.equal("\"Malé\"");
                    expect(first.value.loc.start.column).to.equal(11);
                    expect(first.value.loc.end.column).to.equal(17);

                    const values = items.value.members.map(member => {
                        const { loc, value } = member.value;
                        expect(text.slice(loc.start.offset, loc.end.offset)).to.equal(`"${value}"`);
                        return value;
                    });

                    expect(values).to.deep.equal(["€3", "🎉"]);
                });

                it("should parse escaped control characters in JSON strings", () => {
                    const text = "\"\\u0000\\u0001\\u001F\\n\\r\\t\"";
                    const expected = "\u0000\u0001\u001F\n\r\t";

                    ["json", "jsonc"].forEach(mode => {
                        expect(parse(text, { mode }).body.value).to.equal(expected);
                    });
                });

                it("should parse string escapes correctly without crashing Node.js", () => {
                    const text = "'\\b\\f\\n\\r\\t\\v\\0\\x0f\\u01fF\\\n\\\r\n\\\r\\\u2028\\\u2029\\a\\'\\\"'";
                    const result = parse(text, { mode: "json5" });
                    const expected = json5.parse(text);

                    expect(result.body.value).to.deep.equal(expected);
                });

                it("should parse a string with \\u2028 correctly" , () => {
                    const text = "foo\\\u2029bar";
                    const textToParse = json5.stringify(text);
                    const result = parse(textToParse, { mode: "json5" });
                    const expected = json5.parse(textToParse);

                    expect(result.body.value).to.deep.equal(expected);
                });
            });

            describe("Document range and location", () => {
                it("should include trailing whitespace in document range and location", () => {
                    const text = " {} ";
                    const result = parse(text, { ranges: true });
                    
                    expect(result.loc.start).to.deep.equal({ line: 1, column: 1, offset: 0 });
                    expect(result.loc.end).to.deep.equal({ line: 1, column: 5, offset: 4 });
                    expect(result.range).to.deep.equal([0, 4]);
                });

                it("should include trailing newline in document range and location", () => {
                    const text = "{}\n";
                    const result = parse(text, { ranges: true });
                    
                    expect(result.loc.start).to.deep.equal({ line: 1, column: 1, offset: 0 });
                    expect(result.loc.end).to.deep.equal({ line: 2, column: 1, offset: 3 });
                    expect(result.range).to.deep.equal([0, 3]);
                });
            });

            describe("Element range", () => {
                ["json", "jsonc", "json5"].forEach(mode => {
                    it(`should include a range on array elements in ${mode} mode`, () => {
                        const text = "[1, {}]";
                        const result = parse(text, { mode, ranges: true });

                        expect(result.body.elements[0].range).to.deep.equal([1, 2]);
                        expect(result.body.elements[1].range).to.deep.equal([4, 6]);
                    });
                });
            });
        });

    });
});
