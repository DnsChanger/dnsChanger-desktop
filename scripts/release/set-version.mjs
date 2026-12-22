/**
 * Puts the version of a release into the files that carry it, before building.
 * Usage: node set-version.mjs <version>
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

const FILES = ['rust/crates/app/tauri.conf.json', 'rust/Cargo.toml']

export function releaseVersion(input) {
	const version = input.trim().replace(/^v/, '')

	// Installed apps compare plain numbers only; a suffix would stop their updates.
	if (!/^\d+\.\d+\.\d+$/.test(version))
		throw new Error(`Not a version like 3.0.1: "${input}"`)

	if (Number(version.split('.')[0]) < 3)
		throw new Error('This builds the Rust app, which starts at 3.0.0')

	return version
}

export function withVersion(text, version) {
	// The app's own line: "version": "x" in JSON, or a line starting with version in TOML.
	const line = /^(\s*"version":\s*"|version\s*=\s*")[^"]*"/m

	if (!line.test(text)) throw new Error('No version to replace')

	return text.replace(line, `$1${version}"`)
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
	const version = releaseVersion(process.argv[2] ?? '')
	const root = join(import.meta.dirname, '../..')

	for (const file of FILES) {
		const path = join(root, file)

		writeFileSync(path, withVersion(readFileSync(path, 'utf8'), version))
	}

	console.log(version)
}
