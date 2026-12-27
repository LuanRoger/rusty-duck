import { ENV } from "varlock/env";

export function GET() {
    const origin = new URL(ENV.SITE_URL).origin.replaceAll("&", "&amp;").replaceAll('"', "&quot;");

    return new Response(`<?xml version="1.0" encoding="UTF-8"?>
<OpenSearchDescription xmlns="http://a9.com/-/spec/opensearch/1.1/">
    <ShortName>Rusty Duck</ShortName>
    <Description>Fast search with bangs</Description>
    <InputEncoding>UTF-8</InputEncoding>
    <Url
        type="text/html"
        template="${origin}/search?q={searchTerms}"
    />
    <Url
        type="application/x-suggestions+json"
        template="${origin}/suggest?q={searchTerms}"
    />
</OpenSearchDescription>
`, {
        headers: { "Content-Type": "application/opensearchdescription+xml" },
    });
}
