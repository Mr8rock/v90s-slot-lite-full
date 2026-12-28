package main

import (
	"bytes"
	"crypto/tls"
	"crypto/x509"
	_ "embed"
	"encoding/json"
	"fmt"
	"image"
	"image/png"
	"io"
	"net/http"
	"net/url"
	"os"
	"strings"
	"time"

	_ "golang.org/x/image/webp"
)

//go:embed cacert.pem
var roots []byte

type entry struct {
	Real string   `json:"support-texture"`
	Logo string   `json:"wheel"`
	CRCs []string `json:"crcs"`
}

func run() error {
	pool := x509.NewCertPool()
	if !pool.AppendCertsFromPEM(roots) {
		return fmt.Errorf("certificate bundle")
	}
	client := &http.Client{Timeout: 18 * time.Second, Transport: &http.Transport{Proxy: http.ProxyFromEnvironment, TLSClientConfig: &tls.Config{RootCAs: pool, MinVersion: tls.VersionTLS12}}}
	index := len(os.Args) == 2 && os.Args[1] == "index"
	addr := "https://art.slot-cfw.fyi/index.json"
	if !index {
		if len(os.Args) != 3 {
			return fmt.Errorf("expected URL and output")
		}
		u, e := url.Parse(os.Args[1])
		if e != nil || u.Scheme != "https" || (u.Host != "art.slot-cfw.fyi" && u.Host != "raw.githubusercontent.com") {
			return fmt.Errorf("invalid image URL")
		}
		addr = u.String()
	}
	resp, e := client.Get(addr)
	if e != nil {
		return e
	}
	defer resp.Body.Close()
	if !index && resp.StatusCode == 404 {
		fmt.Print("404")
		return nil
	}
	if resp.StatusCode != 200 {
		return fmt.Errorf("HTTP %d", resp.StatusCode)
	}
	const limit = 12 << 20
	b, e := io.ReadAll(io.LimitReader(resp.Body, limit+1))
	if e != nil {
		return e
	}
	if len(b) > limit {
		return fmt.Errorf("oversize")
	}
	if index {
		var rows map[string]entry
		if e = json.Unmarshal(b, &rows); e != nil {
			return e
		}
		var out strings.Builder
		for crc, v := range rows {
			if strings.ContainsAny(v.Real+v.Logo, "\t\r\n") {
				continue
			}
			for _, k := range append(v.CRCs, crc) {
				fmt.Fprintf(&out, "%s\t%s\t%s\n", k, v.Real, v.Logo)
			}
		}
		_, e = io.WriteString(os.Stdout, out.String())
		return e
	}
	cfg, _, e := image.DecodeConfig(bytes.NewReader(b))
	if e != nil {
		return e
	}
	if cfg.Width <= 0 || cfg.Height <= 0 || int64(cfg.Width)*int64(cfg.Height) > 4194304 {
		return fmt.Errorf("image dimensions")
	}
	im, _, e := image.Decode(bytes.NewReader(b))
	if e != nil {
		return e
	}
	f, e := os.OpenFile(os.Args[2], os.O_WRONLY|os.O_TRUNC, 0600)
	if e != nil {
		return e
	}
	e = png.Encode(f, im)
	ec := f.Close()
	if e != nil {
		return e
	}
	if ec != nil {
		return ec
	}
	fmt.Print("200")
	return nil
}

func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
