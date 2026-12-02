import assert from 'node:assert/strict'
import test from 'node:test'
import { errorText } from './error-text.ts'

test('errorText keeps a string as it is', () => {
  assert.equal(errorText('Process 999999 is already gone.'), 'Process 999999 is already gone.')
})

test('errorText reads an Error message', () => {
  assert.equal(errorText(new Error('/nope isn’t a folder')), '/nope isn’t a folder')
})

test('errorText reads the host body object the bridge throws', () => {
  assert.equal(errorText({ error: 'Process 999999 is already gone.' }), 'Process 999999 is already gone.')
})

test('errorText reads a bridge CallError with status and message', () => {
  assert.equal(errorText({ status: 400, message: 'Process 999999 is already gone.' }), 'Process 999999 is already gone.')
})

test('errorText reads a nested error object', () => {
  assert.equal(errorText({ error: { message: 'No such task' } }), 'No such task')
})

test('errorText falls back to JSON for any other object', () => {
  assert.equal(errorText({ code: 'E_NO_TASK', task: 'x' }), '{"code":"E_NO_TASK","task":"x"}')
})

test('errorText never answers [object Object]', () => {
  assert.notEqual(errorText({ error: 'boom' }), '[object Object]')
  assert.notEqual(errorText({ message: 'boom' }), '[object Object]')
})
