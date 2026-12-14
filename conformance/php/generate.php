<?php

// Runs every case in ../cases through intervention/validation 4.7.0 and writes
// ../fixtures/<group>.json with deterministic formatting and provenance.

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use Illuminate\Container\Container;
use Illuminate\Filesystem\Filesystem;
use Illuminate\Translation\FileLoader;
use Illuminate\Translation\Translator;
use Illuminate\Validation\Factory as ValidatorFactory;
use Intervention\Validation\Laravel\ValidationServiceProvider;
use Intervention\Validation\Rule;
use Intervention\Validation\Rules\AustrianInsuranceNumber;
use Intervention\Validation\Rules\Base64;
use Intervention\Validation\Rules\Bic;
use Intervention\Validation\Rules\Camelcase;
use Intervention\Validation\Rules\Cidr;
use Intervention\Validation\Rules\CountryCode;
use Intervention\Validation\Rules\Creditcard;
use Intervention\Validation\Rules\CurrencyCode;
use Intervention\Validation\Rules\DataUri;
use Intervention\Validation\Rules\Domainname;
use Intervention\Validation\Rules\Ean;
use Intervention\Validation\Rules\Grid;
use Intervention\Validation\Rules\Gtin;
use Intervention\Validation\Rules\Hexadecimalcolor;
use Intervention\Validation\Rules\Hslcolor;
use Intervention\Validation\Rules\Hsvcolor;
use Intervention\Validation\Rules\Htmlclean;
use Intervention\Validation\Rules\Iban;
use Intervention\Validation\Rules\Imei;
use Intervention\Validation\Rules\Isbn;
use Intervention\Validation\Rules\Isin;
use Intervention\Validation\Rules\Isrc;
use Intervention\Validation\Rules\Issn;
use Intervention\Validation\Rules\Jwt;
use Intervention\Validation\Rules\Kebabcase;
use Intervention\Validation\Rules\LanguageCode;
use Intervention\Validation\Rules\LanguageTag;
use Intervention\Validation\Rules\Latitude;
use Intervention\Validation\Rules\LatLng;
use Intervention\Validation\Rules\Longitude;
use Intervention\Validation\Rules\Lowercase;
use Intervention\Validation\Rules\Luhn;
use Intervention\Validation\Rules\MimeType;
use Intervention\Validation\Rules\Postalcode;
use Intervention\Validation\Rules\Semver;
use Intervention\Validation\Rules\Slug;
use Intervention\Validation\Rules\Snakecase;
use Intervention\Validation\Rules\Titlecase;
use Intervention\Validation\Rules\Ulid;
use Intervention\Validation\Rules\Uppercase;
use Intervention\Validation\Rules\Username;
use Intervention\Validation\Rules\Vin;

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

// Remove stale fixture files before regenerating.
foreach (glob($outDir . '/*.json') ?: [] as $existing) {
    unlink($existing);
}

$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true, flags: JSON_THROW_ON_ERROR);
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $versions[$package['name']] = $package['version'];
}
ksort($versions);

$caseFiles = glob($casesDir . '/*.json') ?: [];
sort($caseFiles);

foreach ($caseFiles as $file) {
    $group = basename($file, '.json');
    $cases = json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR);
    $out = [];
    foreach ($cases['cases'] as $case) {
        $entry = [
            'id' => $case['id'],
            'fn' => $case['fn'],
            'in' => $case['in'] ?? new stdClass(),
            'out' => dispatch($case),
        ];
        if (array_key_exists('ability', $case)) {
            $entry['ability'] = $case['ability'];
        }
        $out[] = $entry;
    }
    $fixture = [
        'generated_by' => [
            'generator' => 'conformance/php/generate.php',
            'format_version' => 1,
            'php' => PHP_VERSION,
            'icu' => defined('INTL_ICU_VERSION') ? INTL_ICU_VERSION : null,
            'packages' => $versions,
        ],
        'group' => $group,
        'cases' => $out,
    ];
    file_put_contents(
        "$outDir/$group.json",
        json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n",
    );
}

/** @param array<string, mixed> $case */
function dispatch(array $case): mixed
{
    $fn = $case['fn'];
    $in = $case['in'] ?? [];

    return match ($fn) {
        'rule.is_valid' => runRuleIsValid($in),
        'rule.construct_error' => runRuleConstructError($in),
        'isin.normalize' => ['normalized' => (new Isin())->normalize((string) $in['value'])],
        'provider.shortnames' => runProviderShortnames(),
        'provider.unknown_rule' => runProviderUnknownRule((string) $in['rule']),
        'translations.locales' => runTranslationsLocales(),
        'translations.catalog' => runTranslationsCatalog((string) $in['locale']),
        default => throw new InvalidArgumentException("unknown fn {$fn}"),
    };
}

/**
 * @param array<string, mixed> $in
 * @return array<string, mixed>
 */
function runRuleIsValid(array $in): array
{
    $ruleName = (string) $in['rule'];
    $options = $in['options'] ?? [];
    $value = $in['value'] ?? null;
    $expectError = (bool) ($in['expect_error'] ?? false);

    $rule = buildRule($ruleName, $options);
    if ($rule instanceof Postalcode && isset($in['data']) && is_array($in['data'])) {
        $rule->setData($in['data']);
    }

    if ($expectError) {
        try {
            return ['valid' => $rule->isValid($value), 'error' => null];
        } catch (Throwable $e) {
            return ['valid' => false, 'error' => get_class($e)];
        }
    }

    return ['valid' => $rule->isValid($value)];
}

/**
 * @param array<string, mixed> $in
 * @return array<string, mixed>
 */
function runRuleConstructError(array $in): array
{
    $ruleName = (string) $in['rule'];
    $options = $in['options'] ?? [];

    try {
        buildRule($ruleName, $options);
        return ['error' => null];
    } catch (Throwable $e) {
        return [
            'error' => get_class($e),
            'message' => $e->getMessage(),
        ];
    }
}

/**
 * @param array<string, mixed> $options
 */
function buildRule(string $ruleName, array $options): Rule
{
    return match ($ruleName) {
        'austrianinsurancenumber' => new AustrianInsuranceNumber(),
        'base64' => new Base64(),
        'bic' => new Bic(),
        'camelcase' => new Camelcase(),
        'cidr' => new Cidr(),
        'countrycode' => new CountryCode(
            format: (string) ($options['format'] ?? CountryCode::ALPHA2),
            strict: (bool) ($options['strict'] ?? true),
        ),
        'creditcard' => new Creditcard(),
        'currencycode' => new CurrencyCode(
            format: (string) ($options['format'] ?? CurrencyCode::ALPHA),
            strict: (bool) ($options['strict'] ?? true),
        ),
        'datauri' => new DataUri(
            media_types: array_key_exists('media_types', $options) ? $options['media_types'] : null,
        ),
        'domainname' => new Domainname(),
        'ean' => array_key_exists('lengths', $options) ? new Ean($options['lengths']) : new Ean(),
        'grid' => new Grid(),
        'gtin' => array_key_exists('lengths', $options) ? new Gtin($options['lengths']) : new Gtin(),
        'hexadecimalcolor' => array_key_exists('lengths', $options)
            ? new Hexadecimalcolor($options['lengths'])
            : new Hexadecimalcolor(),
        'hslcolor' => new Hslcolor(),
        'hsvcolor' => new Hsvcolor(),
        'htmlclean' => new Htmlclean(),
        'iban' => new Iban(),
        'imei' => new Imei(),
        'isbn' => array_key_exists('lengths', $options) ? new Isbn($options['lengths']) : new Isbn(),
        'isin' => new Isin(),
        'isrc' => new Isrc(),
        'issn' => new Issn(),
        'jwt' => new Jwt(),
        'kebabcase' => new Kebabcase(),
        'languagecode' => new LanguageCode(strict: (bool) ($options['strict'] ?? true)),
        'languagetag' => new LanguageTag(
            delimiter: (string) ($options['delimiter'] ?? '-'),
            allowScript: (bool) ($options['allow_script'] ?? false),
            allowRegion: (bool) ($options['allow_region'] ?? true),
            allowVariants: (bool) ($options['allow_variants'] ?? false),
            allowExtensions: (bool) ($options['allow_extensions'] ?? false),
            allowPrivateUse: (bool) ($options['allow_private_use'] ?? false),
            strict: (bool) ($options['strict'] ?? true),
        ),
        'latitude' => new Latitude(),
        'latlng' => new LatLng(),
        'longitude' => new Longitude(),
        'lowercase' => new Lowercase(),
        'luhn' => new Luhn(),
        'mimetype' => new MimeType(),
        'postalcode' => isset($options['reference'])
            ? Postalcode::reference((string) $options['reference'])
            : (isset($options['countrycodes']) ? Postalcode::countrycode($options['countrycodes']) : new Postalcode()),
        'semver' => new Semver(),
        'slug' => new Slug(),
        'snakecase' => new Snakecase(),
        'titlecase' => new Titlecase(),
        'ulid' => new Ulid(),
        'uppercase' => new Uppercase(),
        'username' => new Username(),
        'vin' => new Vin(checkDigit: (bool) ($options['check_digit'] ?? false)),
        default => throw new InvalidArgumentException("unknown rule {$ruleName}"),
    };
}

/** @return array<string, mixed> */
function runProviderShortnames(): array
{
    $app = new Container();
    $loader = new FileLoader(new Filesystem(), __DIR__ . '/vendor/intervention/validation/src/lang');
    $translator = new Translator($loader, 'en');
    $factory = new ValidatorFactory($translator, $app);

    $app->instance('translator', $translator);
    $app->instance('validator', $factory);

    $provider = new ValidationServiceProvider($app);
    $provider->boot();

    $ref = new ReflectionMethod($provider, 'ruleShortnames');
    $names = $ref->invoke($provider);
    sort($names);

    return [
        'count' => count($names),
        'rules' => $names,
        'provides' => $provider->provides(),
    ];
}

/** @return array<string, mixed> */
function runProviderUnknownRule(string $rule): array
{
    $app = new Container();
    $provider = new ValidationServiceProvider($app);
    $ref = new ReflectionMethod($provider, 'interventionRule');

    try {
        $ref->invoke($provider, $rule, []);
        return ['error' => null];
    } catch (Throwable $e) {
        return [
            'error' => get_class($e),
            'message' => $e->getMessage(),
        ];
    }
}

/** @return array<string, mixed> */
function runTranslationsLocales(): array
{
    $langDir = __DIR__ . '/vendor/intervention/validation/src/lang';
    $locales = array_values(array_diff(scandir($langDir) ?: [], ['.', '..']));
    sort($locales);

    return ['locales' => $locales];
}

/** @return array<string, mixed> */
function runTranslationsCatalog(string $locale): array
{
    $file = __DIR__ . '/vendor/intervention/validation/src/lang/' . $locale . '/validation.php';
    if (!is_file($file)) {
        throw new InvalidArgumentException("unknown locale {$locale}");
    }
    /** @var array<string, string> $messages */
    $messages = require $file;
    ksort($messages);

    return [
        'locale' => $locale,
        'messages' => $messages,
    ];
}
